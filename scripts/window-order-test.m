// Check which window the bar must go below after a click outside Hover.
// Uses window list fixtures only. Opens no window and sends no input.
#import <ApplicationServices/ApplicationServices.h>
#include <assert.h>
#include "../src-rust/native/desktop.m"

static NSDictionary *win(NSInteger number, pid_t pid, int layer, CGRect r) {
    return @{
        (id)kCGWindowNumber : @(number),
        (id)kCGWindowOwnerPID : @(pid),
        (id)kCGWindowLayer : @(layer),
        (id)kCGWindowAlpha : @1,
        (id)kCGWindowBounds : CFBridgingRelease(CGRectCreateDictionaryRepresentation(r)),
    };
}

int main(void) {
    @autoreleasepool {
        pid_t own = getpid(), app = own + 1;
        NSDictionary *bar = win(10, own, 0, CGRectMake(800, 500, 470, 370));
        NSDictionary *editor = win(20, app, 0, CGRectMake(0, 0, 3440, 1440));
        NSDictionary *menu = win(30, app, 24, CGRectMake(0, 0, 3440, 32));
        CGPoint inEditor = CGPointMake(200, 700);
        // The active app's key window lies under the bar: a click there lowers the bar.
        assert([windowAboveBar(@[ bar, editor ], 10, inEditor, own) isEqual:@20]);
        // The clicked window is already above the bar: nothing to do.
        assert(!windowAboveBar(@[ editor, bar ], 10, inEditor, own));
        // A click on the menu bar or empty desktop leaves the bar alone.
        assert(!windowAboveBar(@[ menu, bar ], 10, CGPointMake(10, 10), own));
        assert(!windowAboveBar(@[ bar ], 10, inEditor, own));
        // Hover's own windows never count as the clicked window.
        NSDictionary *console = win(11, own, 0, CGRectMake(0, 0, 3440, 1440));
        assert(!windowAboveBar(@[ bar, console ], 10, inEditor, own));
        // The topmost window under the click decides, not one further back.
        NSDictionary *front = win(21, app + 1, 0, CGRectMake(100, 600, 400, 400));
        assert(!windowAboveBar(@[ front, bar, editor ], 10, inEditor, own));
        puts("window order checks passed");
    }
    return 0;
}
