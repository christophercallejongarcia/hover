//! Which Chrome profile a Claude in Chrome browser belongs to.
//!
//! The extension makes a random device ID the first time it runs in a
//! profile and keeps it in that profile's extension storage. Claude Code
//! reports the same ID for a connected browser. So the ID ties a connected
//! browser to one profile folder, and the user does not have to give the
//! browser a name first.
//!
//! Only that one value is read. The storage is a LevelDB folder that Chrome
//! holds open, so its files are read as they are and never opened as a
//! database, locked or changed. Anything unexpected ends in "not known".
use std::path::Path;

/// The Chrome Web Store ID of Claude in Chrome.
const EXTENSION: &str = "fcoeoabgfenejglbffodgkkbkcdhcgfn";
/// The `chrome.storage.local` key that holds the device ID.
const KEY: &[u8] = b"bridgeDeviceId";
const MAX_FILE: u64 = 64 << 20;
const MAX_BLOCK: usize = 16 << 20;
const TABLE_MAGIC: [u8; 8] = 0xdb47_7524_8b80_fb57_u64.to_le_bytes();

/// The newest write to the key seen so far: its sequence number, and the
/// value unless that write removed the key.
type Newest = Option<(u64, Option<Vec<u8>>)>;

fn keep(newest: &mut Newest, sequence: u64, value: Option<&[u8]>) {
    if newest.as_ref().is_none_or(|(seen, _)| sequence >= *seen) {
        *newest = Some((sequence, value.map(<[u8]>::to_vec)));
    }
}

/// The device ID of Claude in Chrome in this profile folder, in lower case.
/// `None` when the extension has never run there or the storage cannot be
/// read with certainty.
pub(crate) fn device_id(profile: &Path) -> Option<String> {
    let folder = profile.join("Local Extension Settings").join(EXTENSION);
    let mut newest = None;
    for entry in std::fs::read_dir(folder).ok()?.flatten().take(4096) {
        let path = entry.path();
        let kind = path.extension().and_then(|e| e.to_str());
        if !matches!(kind, Some("log" | "ldb" | "sst"))
            || !entry
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= MAX_FILE)
        {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        if kind == Some("log") {
            read_log(&bytes, &mut newest);
        } else {
            read_table(&bytes, &mut newest);
        }
    }
    // The value is stored as JSON text: a quoted UUID.
    let id: String = serde_json::from_slice(&newest?.1?).ok()?;
    uuid::Uuid::parse_str(&id)
        .ok()
        .map(|id| id.hyphenated().to_string())
}

fn varint(bytes: &[u8]) -> Option<(usize, &[u8])> {
    let mut value = 0u64;
    for (at, byte) in bytes.iter().enumerate().take(10) {
        value |= u64::from(byte & 0x7f) << (7 * at);
        if byte & 0x80 == 0 {
            return Some((usize::try_from(value).ok()?, &bytes[at + 1..]));
        }
    }
    None
}

/// A length followed by that many bytes.
fn slice(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let (len, rest) = varint(bytes)?;
    (rest.len() >= len).then(|| rest.split_at(len))
}

/// The write-ahead log: 32 KiB blocks of records, each a batch of writes or
/// a piece of one. A record that Chrome is still writing ends the read.
fn read_log(file: &[u8], newest: &mut Newest) {
    let mut batch = Vec::new();
    for block in file.chunks(32 << 10) {
        let mut rest = block;
        while rest.len() >= 7 {
            let len = usize::from(u16::from_le_bytes([rest[4], rest[5]]));
            let kind = rest[6];
            let Some(data) = rest.get(7..7 + len) else {
                return;
            };
            match kind {
                // Zeroes fill the end of a block.
                0 => break,
                // A whole batch, or its first piece.
                1 | 2 => {
                    batch.clear();
                    batch.extend_from_slice(data);
                }
                3 | 4 => batch.extend_from_slice(data),
                _ => return,
            }
            if matches!(kind, 1 | 4) {
                read_batch(&batch, newest);
            }
            rest = &rest[7 + len..];
        }
    }
}

fn read_batch(batch: &[u8], newest: &mut Newest) {
    let (Some(first), Some(count)) = (batch.get(..8), batch.get(8..12)) else {
        return;
    };
    let first = u64::from_le_bytes(first.try_into().unwrap());
    let count = u32::from_le_bytes(count.try_into().unwrap());
    let mut rest = &batch[12..];
    for nth in 0..u64::from(count) {
        let Some((&tag, after)) = rest.split_first() else {
            return;
        };
        let Some((key, after)) = slice(after) else {
            return;
        };
        let sequence = first.saturating_add(nth);
        rest = match tag {
            0 => {
                if key == KEY {
                    keep(newest, sequence, None);
                }
                after
            }
            1 => {
                let Some((value, after)) = slice(after) else {
                    return;
                };
                if key == KEY {
                    keep(newest, sequence, Some(value));
                }
                after
            }
            _ => return,
        };
    }
}

/// A sorted table: data blocks, then an index block that lists them, then a
/// footer that says where the index is.
fn read_table(file: &[u8], newest: &mut Newest) {
    let Some(footer) = file.len().checked_sub(48).map(|at| &file[at..]) else {
        return;
    };
    if footer[40..] != TABLE_MAGIC {
        return;
    }
    let index = slice_handle(footer)
        .and_then(|(_, rest)| slice_handle(rest))
        .and_then(|(index, _)| block(file, index));
    let Some(index) = index else {
        return;
    };
    entries(&index, |_, place| {
        let Some(data) = slice_handle(place).and_then(|(place, _)| block(file, place)) else {
            return;
        };
        entries(&data, |key, value| {
            // A stored key ends in eight bytes: sequence number and kind.
            let Some(at) = key.len().checked_sub(8) else {
                return;
            };
            if &key[..at] != KEY {
                return;
            }
            let tail = u64::from_le_bytes(key[at..].try_into().unwrap());
            match tail & 0xff {
                0 => keep(newest, tail >> 8, None),
                1 => keep(newest, tail >> 8, Some(value)),
                _ => {}
            }
        });
    });
}

/// Where a block starts and how long it is.
fn slice_handle(bytes: &[u8]) -> Option<((usize, usize), &[u8])> {
    let (offset, rest) = varint(bytes)?;
    let (size, rest) = varint(rest)?;
    Some(((offset, size), rest))
}

/// One block of a table. The byte after it says whether it is compressed.
fn block(file: &[u8], (offset, size): (usize, usize)) -> Option<Vec<u8>> {
    let end = offset.checked_add(size)?;
    let raw = file.get(offset..end)?;
    match *file.get(end)? {
        0 => Some(raw.to_vec()),
        1 => unsnap(raw),
        _ => None,
    }
}

/// Every key and value in a block. Each key is stored as the part it does
/// not share with the key before it.
fn entries(block: &[u8], mut each: impl FnMut(&[u8], &[u8])) {
    let Some(count_at) = block.len().checked_sub(4) else {
        return;
    };
    let restarts = u32::from_le_bytes(block[count_at..].try_into().unwrap()) as usize;
    let Some(end) = restarts
        .checked_mul(4)
        .and_then(|len| count_at.checked_sub(len))
    else {
        return;
    };
    let mut rest = &block[..end];
    let mut key = Vec::new();
    while !rest.is_empty() {
        let Some((shared, after)) = varint(rest) else {
            return;
        };
        let Some((fresh, after)) = varint(after) else {
            return;
        };
        let Some((value_len, after)) = varint(after) else {
            return;
        };
        let (Some(end_key), true) = (fresh.checked_add(value_len), shared <= key.len()) else {
            return;
        };
        if after.len() < end_key {
            return;
        }
        key.truncate(shared);
        key.extend_from_slice(&after[..fresh]);
        each(&key, &after[fresh..end_key]);
        rest = &after[end_key..];
    }
}

/// Undo Snappy block compression: a length, then literal runs and copies of
/// bytes already written.
fn unsnap(data: &[u8]) -> Option<Vec<u8>> {
    let (len, mut rest) = varint(data)?;
    if len > MAX_BLOCK {
        return None;
    }
    let mut out = Vec::with_capacity(len);
    while let Some((&tag, after)) = rest.split_first() {
        let (count, offset, after) = match tag & 3 {
            0 => {
                let short = usize::from(tag >> 2);
                let (count, after) = if short < 60 {
                    (short + 1, after)
                } else {
                    let width = short - 59;
                    let mut wide = [0u8; 4];
                    wide[..width].copy_from_slice(after.get(..width)?);
                    (u32::from_le_bytes(wide) as usize + 1, &after[width..])
                };
                if after.len() < count || out.len() + count > len {
                    return None;
                }
                out.extend_from_slice(&after[..count]);
                rest = &after[count..];
                continue;
            }
            1 => {
                let low = usize::from(*after.first()?);
                (
                    usize::from((tag >> 2) & 7) + 4,
                    usize::from(tag >> 5) << 8 | low,
                    &after[1..],
                )
            }
            2 => {
                let far = after.get(..2)?;
                (
                    usize::from(tag >> 2) + 1,
                    usize::from(u16::from_le_bytes([far[0], far[1]])),
                    &after[2..],
                )
            }
            _ => {
                let far = after.get(..4)?;
                (
                    usize::from(tag >> 2) + 1,
                    u32::from_le_bytes(far.try_into().unwrap()) as usize,
                    &after[4..],
                )
            }
        };
        if offset == 0 || offset > out.len() || out.len() + count > len {
            return None;
        }
        // A copy may run into the bytes it is writing.
        for _ in 0..count {
            out.push(out[out.len() - offset]);
        }
        rest = after;
    }
    (out.len() == len).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: &str = "c0dd2986-efda-4889-bf1b-f3456c241a5c";
    const OLD: &str = "11111111-2222-4333-8444-555555555555";

    fn var(mut n: usize) -> Vec<u8> {
        let mut out = Vec::new();
        while n >= 0x80 {
            out.push((n & 0x7f) as u8 | 0x80);
            n >>= 7;
        }
        out.push(n as u8);
        out
    }
    fn quoted(id: &str) -> Vec<u8> {
        format!("\"{id}\"").into_bytes()
    }
    /// One put per pair, or a delete when the value is `None`.
    fn batch(first: u64, writes: &[(&[u8], Option<&[u8]>)]) -> Vec<u8> {
        let mut out = first.to_le_bytes().to_vec();
        out.extend((writes.len() as u32).to_le_bytes());
        for (key, value) in writes {
            out.push(u8::from(value.is_some()));
            out.extend(var(key.len()));
            out.extend(*key);
            if let Some(value) = value {
                out.extend(var(value.len()));
                out.extend(*value);
            }
        }
        out
    }
    fn record(kind: u8, data: &[u8]) -> Vec<u8> {
        let mut out = vec![0; 4];
        out.extend((data.len() as u16).to_le_bytes());
        out.push(kind);
        out.extend(data);
        out
    }
    /// A block of whole keys with one restart point.
    fn block_of(rows: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
        let mut out = Vec::new();
        for (key, value) in rows {
            out.extend([var(0), var(key.len()), var(value.len())].concat());
            out.extend(key);
            out.extend(value);
        }
        out.extend(0u32.to_le_bytes());
        out.extend(1u32.to_le_bytes());
        out
    }
    fn stored(key: &[u8], sequence: u64, kind: u8) -> Vec<u8> {
        let mut out = key.to_vec();
        out.extend((sequence << 8 | u64::from(kind)).to_le_bytes());
        out
    }
    /// Snappy with literal runs only, which every reader must accept.
    fn snap(data: &[u8]) -> Vec<u8> {
        let mut out = var(data.len());
        for run in data.chunks(60) {
            out.push(((run.len() - 1) as u8) << 2);
            out.extend(run);
        }
        out
    }
    fn table(rows: &[(Vec<u8>, Vec<u8>)], compress: bool) -> Vec<u8> {
        let data = block_of(rows);
        let data = if compress { snap(&data) } else { data };
        let mut file = data.clone();
        file.push(u8::from(compress));
        file.extend([0; 4]);
        let place = [var(0), var(data.len())].concat();
        let index = block_of(&[(stored(b"zz", 0, 1), place)]);
        let index_at = file.len();
        file.extend(&index);
        file.extend([0; 5]);
        let mut footer = [var(0), var(0), var(index_at), var(index.len())].concat();
        footer.resize(40, 0);
        footer.extend(TABLE_MAGIC);
        file.extend(footer);
        file
    }
    fn profile(files: &[(&str, Vec<u8>)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("Local Extension Settings").join(EXTENSION);
        std::fs::create_dir_all(&store).unwrap();
        for (name, bytes) in files {
            std::fs::write(store.join(name), bytes).unwrap();
        }
        dir
    }

    #[test]
    fn snappy_copies_may_overlap_and_bad_input_is_refused() {
        // "abc", then nine more bytes copied from three bytes back.
        assert_eq!(
            unsnap(&[12, 2 << 2, b'a', b'b', b'c', 0x15, 3]).unwrap(),
            b"abcabcabcabc"
        );
        let long = vec![7u8; 300];
        assert_eq!(unsnap(&snap(&long)).unwrap(), long);
        // A copy from before the start, a short body and a wrong length.
        assert!(unsnap(&[4, 0x15, 3]).is_none());
        assert!(unsnap(&[12, 2 << 2, b'a']).is_none());
        assert!(unsnap(&[5, 2 << 2, b'a', b'b', b'c']).is_none());
    }

    #[test]
    fn the_id_is_read_from_the_log_and_from_plain_and_compressed_tables() {
        let put = batch(
            7,
            &[
                (b"other", Some(b"1")),
                (KEY, Some(&quoted(WORK))),
                (b"bridgeDeviceIdx", Some(&quoted(OLD))),
            ],
        );
        let log = profile(&[("000003.log", record(1, &put))]);
        assert_eq!(device_id(log.path()).as_deref(), Some(WORK));

        // A batch split over three records, as a large write is.
        let (head, tail) = put.split_at(10);
        let (middle, tail) = tail.split_at(10);
        let pieces = [record(2, head), record(3, middle), record(4, tail)].concat();
        let split = profile(&[("000003.log", pieces)]);
        assert_eq!(device_id(split.path()).as_deref(), Some(WORK));

        for compress in [false, true] {
            let rows = [
                (stored(b"apple", 3, 1), b"1".to_vec()),
                (stored(KEY, 9, 1), quoted(&WORK.to_uppercase())),
                (stored(b"zebra", 4, 1), b"2".to_vec()),
            ];
            let dir = profile(&[("000005.ldb", table(&rows, compress))]);
            assert_eq!(device_id(dir.path()).as_deref(), Some(WORK), "{compress}");
        }
    }

    #[test]
    fn the_newest_write_wins_across_files() {
        let old = table(&[(stored(KEY, 4, 1), quoted(OLD))], true);
        let new = record(1, &batch(20, &[(KEY, Some(&quoted(WORK)))]));
        let dir = profile(&[("000005.ldb", old.clone()), ("000009.log", new)]);
        assert_eq!(device_id(dir.path()).as_deref(), Some(WORK));

        let removed = record(1, &batch(20, &[(KEY, None)]));
        let dir = profile(&[("000005.ldb", old), ("000009.log", removed)]);
        assert_eq!(device_id(dir.path()), None);
    }

    #[test]
    fn a_missing_damaged_or_foreign_store_gives_no_id() {
        assert_eq!(device_id(tempfile::tempdir().unwrap().path()), None);
        assert_eq!(device_id(profile(&[]).path()), None);

        // Not a UUID, and a table whose data block is cut short.
        let word = record(1, &batch(1, &[(KEY, Some(b"\"Browser 1\""))]));
        assert_eq!(device_id(profile(&[("000003.log", word)]).path()), None);
        let mut cut = table(&[(stored(KEY, 9, 1), quoted(WORK))], true);
        cut.drain(4..12);
        assert_eq!(device_id(profile(&[("000005.ldb", cut)]).path()), None);
        let torn = record(1, &batch(1, &[(KEY, Some(&quoted(WORK)))]));
        let torn = torn[..torn.len() - 6].to_vec();
        assert_eq!(device_id(profile(&[("000003.log", torn)]).path()), None);

        // Another extension's folder in the same profile is never read.
        let dir = tempfile::tempdir().unwrap();
        let other = dir
            .path()
            .join("Local Extension Settings")
            .join("aaaabbbbccccddddeeeeffffgggghhhh");
        std::fs::create_dir_all(&other).unwrap();
        let put = record(1, &batch(1, &[(KEY, Some(&quoted(WORK)))]));
        std::fs::write(other.join("000003.log"), put).unwrap();
        assert_eq!(device_id(dir.path()), None);
    }
}
