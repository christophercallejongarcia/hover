# Changelog

All notable changes to Hover are documented here.

## [Unreleased]

### Floating bar on Mac
- The bar now behaves like a normal window. It moves behind the app you click next, and comes forward again when you click it, click Hover in the Dock, switch to Hover with Cmd-Tab or press Hover's shortcut. A Dock or status item click on a covered bar brings it forward instead of closing it.
- A click in the window you were already working in, such as an editor that stayed active while you typed in the bar, now also moves the bar behind that window. Before, the bar stayed on top because that app never changed.
- While Hover controls your desktop, the bar stays above other windows so Stop is always in reach.
- Turn on **Always on top** under Settings, Appearance to keep the bar above other windows at all times.
- Dragging the bar onto another display, Space or full-screen app still keeps it in front of the window you drop it on.

### Claude Code agent
- Hand a task to Claude Code with its tools on, typed ("Ask Claude Code to ...") or through a new Gemini voice tool. Claude Code uses your own MCP servers, permission rules and command line tools, and reports a short summary back.
- Hover answers each permission request: cards in Safety mode, and in YOLO mode still a card for destructive commands and for sending, posting or deleting. Escape twice stops Claude Code and everything it started.
- Choose a Chrome profile folder for pages Hover opens in Chrome. Claude Code may only use the browser in that profile and stops at sign-in pages. Hover recognises it by the device ID the Claude extension keeps in that profile folder, so the browser needs no special name. Another profile's browser stops the task.
- A request in a Gemini Live Duplex call now reaches Claude Code. The call window refused the hand-off before Hover saw it, so every such request failed.
- A question that names one of your tools, such as "Which Orca items do I have open?", goes to Claude Code in Safety and YOLO mode, typed or spoken. Before, a model without tools answered that it had no access.
- In YOLO mode Claude Code may read from Orca without a card. Every other Orca command needs your approval first.
- When a tool fails for a reason Hover keeps on your computer, the voice now says that it did not work. It no longer makes up a cause.
- A website task, such as "Open example.org in Chrome and tell me the page title" or "search the browser for ...", goes to Claude Code when a Chrome profile folder is chosen, typed or spoken, without asking for Claude Code by name. It then runs in that profile. Before, Hover's own desktop control took whichever window was in front. Built-in commands such as "open example.org" work as before.
- Claude Code is told the Orca commands that list your items, bots and workspaces, so it no longer has to look them up first.
- The steps of a Claude Code task are one line in the floating bar's chat, for example "Claude Code is working · 5 steps". Click it to see each step.

### Chrome profile on Mac
- With a Chrome profile folder chosen, Hover's own desktop control now refuses Chrome windows of every other profile. It says which profile is in front, for example "This Chrome window belongs to the profile “Home”. Hover works only in “Work”." Before, only Claude Code was held to the chosen profile, and Hover read and controlled whichever Chrome window was in front.
- Hover reads the profile from the name Chrome gives the window, in every form Chrome uses, such as "Sam (Work)" for a signed-in profile. A window it cannot place is refused too.
- Chrome in full screen keeps its tab strip, toolbar and bookmarks bar in up to three separate strips. Hover now finds the full-screen window behind all of them. With two strips it still stopped with "Incognito or private window excluded".

### Floating bar and takeover
- Moving the mouse or typing right after you send a request no longer pauses it at once. While Hover only reads and chooses a route, it remembers that input and pauses right before its first desktop action. A request that never acts on the desktop, such as an answer or a hand-off to Claude Code, is not paused. Input during desktop control pauses at once and Escape works as before.
- With the bar open, typed letters go to the request field even when a button holds the focus. Before, they were dropped until you clicked into the field.
- Chrome in full screen with its toolbar shown no longer stops with "Incognito or private window excluded". Hover took the toolbar strip for the window, found no controls to check and stopped to be safe. It now checks and reads the full-screen window itself.

### Voice calls connect on networks with broken IPv6
- A Gemini Live 1, Gemini 4 Live, Duplex socket or Fish Realtime call could hang in "Starting" and end with "Voice handshake timed out". On a network that advertises IPv6 but drops its packets, Hover tried the IPv6 addresses one after another and never reached the working IPv4 address in time. Hover now starts the next address after 250 ms and uses the first one that answers. A call that needed more than 16 seconds now connects in under a second.
- Space no longer starts a call. A stray Space outside a text field placed a call with the provider. Space still interrupts a reply or mutes a running call, and the mic button starts one.
- The mute button appears once a call is connected. During setup it only cancelled the call with "Voice setup cancelled", and it looked like the mic that had just been pressed.
- `cargo run --example voice_call` places a Gemini Live 1 call through Hover's voice engine without a window, microphone or speakers. It prints the setup time, what was heard, the reply and each tool.

### Voice limits and diagnostics
- When Google refuses a voice call with 429, Hover now says which limit applies and when it resets, for example "Gemini Live Duplex has used its daily request limit for this API key. It resets in 19 h 4 min, tomorrow at about 09:01." Until then a new attempt shows the same notice and sends no request with that key. Another key is asked normally.
- A Gemini Live call that the server ends, for example on a spent quota, now ends with a visible message. Before, it ended as a normal "Call ended".
- A repeated error shows as one line in the panel feed.
- Hover writes a short voice log to `voice.log` in its data folder. It records service, setup time, mic packets per turn, whether speech was heard, reply audio and close codes. It never records transcripts, audio, tool arguments, provider error text or keys.

## [0.9.1] - 2026-12-22

### Typing on Mac
- A transparent Notification Center window on macOS 27 could block approved typing in TextEdit. Hover now checks the target app and exact window under that surface on Quartz layer 23, as it already did on layer 21. Input still stops if either check fails.
- Thanks to [@ogreen111](https://github.com/ogreen111) for the [report](https://github.com/promptadvisers/hover/issues/21), [fix and regression tests](https://github.com/promptadvisers/hover/pull/22).

## [0.9.0] - 2026-12-21

### Voice and setup
- Check the selected microphone locally for eight seconds before starting a call.
- Start calls muted and hold the floating bar’s **Hold to talk** button to speak. Release, switch windows or wait 30 seconds to mute again.
- Keep the default microphone muted when the saved device is missing. Pressing Space to interrupt a reply can no longer unmute a call.
- Get specific next steps when a covered control, focus change or expired approval stops a request.

### Phone companion preview
- Pair a browser through a private Tailscale Serve link to request one visible button by name. Each click requires approval on the computer in Safety mode.
- See request status and stop a pending phone request without stopping other desktop work. End the session from either device. A detected double Escape also revokes pairing.
- Mobile Chromium and WebKit were checked over loopback with a simulated desktop. Physical phone connectivity remains unverified.

### Desktop safeguards
- Stop and double Escape cancel requests even while Hover is deciding how to handle them. Common filenames no longer open as web addresses, and sending a shortcut alone never counts as a verified change.
- Skip navigation links for result batches. Recognize browser Back and Forward and count a submitted typing action only once.
- Fish Realtime honors pending stop requests even if transcription stalls or another utterance begins. Saved workflow descriptions omit unquoted typing instructions.
- Stop cancels a pending Fish voice switch. A failed switch cannot restart a stopped call.
- Mac window controls check the chosen window again before moving or minimizing it. The incognito shield stops when it cannot match or finish checking the browser window.
- Unreadable settings start Hover in Device only mode. Saving keeps a backup of the original file.
- Windows launches only recognized apps. It withholds screenshots and OCR when its accessibility scan fails or is incomplete.
- Browser Guard verifies the pairing code before watching a page, checks open shadow roots and retries failed stop signals.

## [0.8.17] - 2026-12-21

### Typing in TextEdit
- In Safety mode, a short request like “Type hello from Hover” in an empty TextEdit document can go straight to a typing approval. A separate click to focus the document could stop the run before any text was sent.
- Hover checks that the requested words appear in two stable readings of the same text area. It never retries an unconfirmed insertion.

## [0.8.16] - 2026-12-21

### Desktop control
- When input interrupts the final click check after approval, Hover waits for Resume and rechecks the original target. The 45-second approval window still applies.
- On Mac, Hover can verify a control beneath a display-sized Dock surface. Both Accessibility and AppKit must confirm the intended recipient. A window that intercepts the click still blocks input.

## [0.8.15] - 2026-12-21

### Chrome tabs and desktop control
- On macOS, “Close the Example Domain tab in Chrome” uses the tab’s own Close button. Hover requires a unique full title and another tab in the window. It checks the remaining tab identities after one press.
- A floating panel on Mac can let input through. Hover now checks the receiving app and window before acting under that kind of panel.
- Voice tools can explain covered controls, changed targets and untrusted instructions without sending window titles or raw error details to the voice service.

## [0.8.14] - 2026-12-20

### Desktop requests
- Hover treats “Can you select the Refresh button?” as a request to click a uniquely named button. The usual checks still run before input. Questions about how to do something stay conversational.
- When you name an app and a follow-up action, Hover can start with the requested app even if the previous window is updating. It checks the destination before sending the next input.
- On Mac, a row or cell surrounding a button can share its label. Hover now distinguishes that layout from two separate buttons. A title change during an early accessibility scan can trigger one fresh capture.

## [0.8.13] - 2026-12-20

### Desktop control
- “Open a new tab” checks for a single added tab in the original browser window. If Hover cannot confirm it, it says so and never repeats the shortcut. On Mac, an inconclusive hit test now has its own message.
- Hover can ignore a standalone “Updated 2s ago” timer while checking an ordinary button. A timer alone cannot confirm a click. A moved button can be selected again before any input. Mac capture can restart once when only the window title changed.
- More spoken commands work locally, including “turn the sound back on”, “visit example dot com” and “open the top four search results in new tabs”. If several controls have the same label, Hover suggests naming a row.

## [0.8.12] - 2026-12-20

### Mac distribution
- The universal Mac app and disk image now require a Developer ID signature, Apple notarization, stapled tickets and Gatekeeper approval before publication. Windows signing is still pending.
- If you installed the earlier Mac build, quit Hover and replace it in Applications. macOS may ask you to confirm permissions again after the change in signing identity.

## [0.8.11] - 2026-12-20

### Downloads
- [GitHub Releases](https://github.com/promptadvisers/hover/releases/latest) now carries a universal Mac disk image, Windows x64 and ARM64 installers, SHA-256 checksums and GitHub build attestations. Each release lists its publisher signing status.

### Appearance
- In Connections > Integrations, choose Light, Dark or Match system. Match system follows the OS by default.
- Linux users can opt into the Omarchy theme in Appearance. Hover bounds palette and name reads, checks contrast and uses built-in colours for approval windows and low-contrast palettes.
- The Wayland widget model and voice menus and console model picker support keyboard navigation and open below their controls.
- The UI audit supports AUDIT_THEME=light, dark, omarchy-dark, omarchy-light or omarchy-low and measures Oklab text colours in sRGB.

### Local models and proxy setup
- Added the CLI proxy preset, credential-free server discovery and first-launch selection for a configured local server. Local keys still require a successful test each session. Codex and Claude CLIs can inherit proxy addresses without embedded credentials. See [model server setup](INTEGRATIONS.md#connect-a-model-server).

### Linux desktop control on Hyprland
- Start with `HOVER_HYPRLAND_CONTROL=1 npm run dev` to try the preview. Floating widgets keep their top centre on resize when Hover can confirm the window and size.
- The adapter reads controls through AT-SPI2, uses Wayland virtual input and supports optional window images with `grim`. It checks for a live stop listener, rechecks the target before each press and blocks input and images for incomplete scans or visible password fields.
- The contributor tested synthetic takeover in a nested session. Physical takeover and the complete app workflow still need testing. See [setup and limitations](docs/LINUX.md).
- Other compositors and X11 report desktop control as unavailable with the next step in `reflexdesk doctor`, which now also prints the compositor, its protocols and the accessibility switch.
- `examples/linux_check.rs` and `scripts/linux-fixture-window.py` check the adapter against a GTK fixture. See `docs/LINUX.md`.

### Honest platform status
- On Linux, `reflexdesk doctor` reports the display session. On Wayland, use compositor bindings for `--toggle` and `--console`. Widget sizing no longer requires global coordinates.
- Linux now builds and starts. Desktop control is available on Hyprland (when stop monitoring is available) and reported as unavailable elsewhere. See `docs/LINUX.md`.
- `platform::capabilities()` states what each operating system supports. The interface, error text, `reflexdesk doctor` and the README matrix all read it.
- Windows: capture no longer refuses every maximized or snapped window, hidden, cloaked and click-through windows are no longer treated as occluders, and a title change mid-scan is no longer a "different window". The shortcut defaults to Ctrl+Alt+Space on Windows and X11. An [opt-in Windows fixture](TESTING.md#4b-windows-desktop-fixture) checks focus changes and synthetic double Escape.
- CI gained an Ubuntu job, a pinned toolchain and a launch check on every system that passes only when the interface reports ready. Steps run under bash so a failing test can no longer pass on Windows.

### Approvals
- Approving a launch no longer stops with "The source window changed" when the window you started from updates by itself while the card waits (a mail list, a feed, a dashboard). After an approval Hover requires the same source window, not identical text. A different window, a private window or an untrusted instruction still stops the launch, and an unreviewed launch still requires identical content.

### Decision 2
- Every reply carries a trace of the models that answered, why, how long they took and what they cost, plus every time a model was not asked. The interface shows it next to the reply.
- Decision 2 now classifies requests that no local rule recognizes, from a fixed list of intents that each map to an existing procedure. On 60 fresh requests, local rules alone recognized 26 and the classifier 57.
- A literal click no longer starts the main model. A Decision 2 outage lets the main model stand in under review in Safety mode and is refused in YOLO mode. A safety refusal is final. A spent budget degrades instead of failing the task.
- The clarity rubric's "several plausible matches" level now escalates. Only Decision 2's scores can waive review of a link or search entry.
- `decision_bench`, `decision_eval`, `routing_eval`, `provider_check` and `native_check` examples reproduce the measurements in `docs/DECISION-2.md`.

### Connected clients
- Added an opt-in **Skip routine approvals in YOLO** switch (off by default, **Connections > Integrations**). With it on, a routine step from a connected client runs in YOLO mode without an approval card. Clients never receive the local YOLO bypass: sensitive apps, money, access, data and external changes are still reviewed, and private windows, protected targets and untrusted instructions are still blocked. `status` reports `localReview: false` while it applies and `reflexdesk doctor` shows the setting.

### First run and providers
- `HOVER_DATA_DIR` runs an isolated profile with its own data, instance lock and no access to saved keys. `reflexdesk doctor` reports what Hover can see (including OS `Input monitoring` permission grant status, `openrouter`/`claude` keys, and `Incognito shield`).
- First-run defaults come from what is installed and configured: explicit `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `OPENROUTER_API_KEY`, `GOOGLE_API_KEY` or `CLAUDE_CODE_OAUTH_TOKEN` keys are selected automatically before falling back to CLIs or local models. The bar says "Set up a model" until one is ready.
- Added **Incognito shield** mode (on by default in **Connections > Desktop access**): avoids reading text, controls, URLs, OCR or screenshots from Incognito, InPrivate or Private Browsing windows, including browser toolbar chrome detection for browsers like Safari and Chrome that omit "Incognito" or "Private" from titles. Password managers and password fields remain unconditionally blocked.
- A text-only model that rejects a screenshot is asked again without it.
- Switch models from chat for Codex, Claude, OpenAI, Anthropic, local servers and compatible APIs. Device only allows local model changes.
- **Test key** sends an optional key to the saved loopback model server with redirects disabled. A successful test enables that key for the session. Restarting, reloading keys or changing the address or protocol requires a fresh test.
- Connect an MCP client offers an Antigravity CLI command.

### Voice and interface
- Voice meters keep moving while the Voice workspace hides the widget, analysers drain into a silent sink, and the renderer idles at rest.
- Closing the Console during a Voice session brings the widget back instead of leaving a live call with no window.
- Microphone failures are explained in plain words, and an unplugged saved microphone falls back to the default.
- Three icons the Voice workspace used were missing from the sprite. The asset build now fails when an icon is referenced but not included.

### Understanding requests
- One normalizer strips conversational lead-ins and trailing politeness for every local rule.
- Workflow save and list, stop, memory, volume, appearance, window tiling, tab batches and Grok hand-off accept ordinary phrasing. "Pause the music" no longer stops Hover, "remember when ..." is no longer stored as a memory, and "make the image warmer" no longer starts a paid generation.
- Tab batches accept results, videos, repositories and other list items and any of six named feeds.

## [0.8.10] - 2026-12-18

### Initial Open-Source Release
- Floating desktop command bar and multi-window Tauri v2 console (`widget`, `console`, `overlay`, `confirm`) for macOS and Windows.
- Native Rust policy gate (`guard.rs`), double-Escape hardware kill switch, physical takeover pause, and single-action 45-second approval cards.
- Independent Execution Model, Voice, and Decision 2 target-selection routing across Codex CLI, Claude Code, OpenAI, Anthropic, Google Gemini, OpenRouter, Ollama/LM Studio loopback servers, and custom HTTPS endpoints.
- Live voice support for Fish Audio Realtime (with in-place voice switching and single spoken receipts), Fish Audio Live 3, Gemini Live 1, Gemini Live Duplex 1, and Gemini 4 Live.
- Built-in Firecrawl Research tables and safe CSV/TSV/JSON/NDJSON exports, Studio image generation/editing, SQLite + FTS5 local Memory and saved Workflows, Code diff proposals, and optional Google Workspace mail/calendar tools.
- Loopback-only MCP server (stdio relay + Streamable HTTP) and Manifest V3 Browser Guard extension.

### Hardening and Polish in Open-Source Export
- Fixed all 7 `cargo clippy --all-targets -- -D warnings` errors and `--no-default-features` warnings.
- Added strict RFC 5322 `Message-ID` / thread validation for Workspace reply drafts, SSRF host blocking for remote compatible endpoints, defense-in-depth URL validation in platform drivers, and agent-loop guard scoring when Decision 2 is disabled.
- Enabled OS capture protection on Hover windows by default (opt-out via `HOVER_ALLOW_CAPTURE=1`).
- Added voice session write timeouts, WebSocket ping keepalives, 5-minute idle and 30-minute hard duration safeguards on native WebSocket voice calls, and separated audio/control channels.
- Fixed Windows drag-and-drop release coordinates, COM STA handling, hook cleanup, and `launch_info_auto`.
- Fixed frontend muted Duplex startup, startup IPC race, `protect()` button state handling, TTS receipt timeout fallback, and `#code-job` keyboard focus ring.
- Optimized Browser Guard (`requestIdleCallback`, 400 ms debounce, open Shadow DOM traversal, removed 2 MB false-positive DoS), pruned 32 unused Phosphor icons, trimmed unused Cargo features, and set `autobins = false`.
