# Movelisk requirements

The [stage 1 decision](decisions/0002-host-and-mvp.md) approves this scope
under the [project constraints](decisions/0001-project-constraints.md).
The following scenarios define required behavior. Verification is pending.

## What the first version must prove

A Windows user can leave a picture on one display, loop a video on another and
play a GIF on a third. Starting a game on the second display stops work there
without interrupting the GIF. Closing the library releases the UI. Quitting
Movelisk returns control of the desktop to Windows.

Target the interactive Windows 10 and 11 desktop with Explorer, a standard user
account and local files. Start with x64 and extended desktops. A mirrored group
has one image source. Treat it as one output and explain the limitation.
No account, network dependency, telemetry, ads or analytics.

## MVP acceptance criteria

| ID | User action or event | Observable result |
| --- | --- | --- |
| LIB-1 | Pick multiple files or drop them into the library | Valid items get a name, type and cached still thumbnail. Each rejected item has a reason. No auto-playing grid. |
| LIB-2 | Rename, remove or relink an item | Only library metadata changes. Confirm removal of an active item, clear affected assignments and preserve the original file. |
| LIB-3 | Restart with a moved, missing or corrupt source | Keep its card and assignments, offer relink or removal, and continue unaffected displays. Never silently substitute another file. |
| OUT-1 | Open the monitor picker | Show relative layout, display number, resolution and active wallpaper. Keep identity separate from display order. |
| OUT-2 | Select a display and click a card | Apply only there. Show success after the first visible frame or verified native apply. On failure retain the previous wallpaper where possible and explain why. |
| OUT-3 | Apply to all or clear one output | Report each result independently. Clearing one display leaves all others unchanged. |
| OUT-4 | Disconnect, rotate, change DPI or reconnect | Recalculate bounds and release lost surfaces. Restore only unambiguous matches. Ask for reassignment when identity is uncertain. |
| PLAY-1 | Play an image, GIF or supported video | Keep stills still. Loop animations using media timestamps. Keep sound off. No black flash caused by clearing the surface at a loop boundary. |
| PLAY-2 | Choose a fit mode, pause, resume or disable animation on one display | Fill crops, fit letterboxes, stretch may distort and center uses original size with clipping. Pausing holds a frame. Disabling restores the desktop on that output and keeps the saved selection. |
| PLAY-3 | Select a frame rate limit | Limit presentation without changing playback speed. Do not duplicate frames on a faster monitor. Measure decode cost separately. |
| WIN-1 | Use icons, selection rectangle, context menu, taskbar, Alt+Tab or Show Desktop | Wallpaper windows do not steal input or focus, cover icons, appear as tasks or block shell operations. |
| WIN-2 | Close the library, reopen it from the tray, then quit | Closing releases UI resources and keeps assignments running. Quit stops all work and restores only state still owned by Movelisk. |
| WIN-3 | Enable launch at sign-in, restart Explorer or sign in again | Autostart is opt-in. Recover the tray and valid assignments once, without duplicate players or elevated privileges. |
| PWR-1 | Lock, turn off the session display or enable pause on battery | Suspend all affected animations. Clearing one reason never overrides another reason or a manual pause. |
| PWR-2 | Enter a full-screen game or fully cover one monitor with an opaque application window | Suspend that display only. Resume when visible and otherwise allowed. Ignore Movelisk wallpaper windows. |
| UI-1 | Open the library or settings | Offer English and Russian, light and dark themes, keyboard navigation, legible DPI scaling and visible active/error states. Decide the visual layout in stage 4. |

## Format boundaries

| Input | First target | Acceptance boundary |
| --- | --- | --- |
| JPEG, JPG, PNG, BMP | MVP | Decode with Windows Imaging Component (WIC), respect orientation, flatten transparency over a defined background and test large dimensions. |
| GIF | MVP | Test partial frames, transparent pixels, disposal modes, delays and indefinite looping. Bound memory by canvas size and queued frames. |
| MP4 | MVP | Start with local unprotected SDR H.264/AVC 8-bit 4:2:0 and a known 1080p test clip. Require a working system decoder. No audio stream needed. |
| Static and animated WebP | Follow-up | Check installed decoder capabilities independently. A still preview does not demonstrate animated playback. |
| WebM, MKV, AVI, MOV | Follow-up | Test specific container/codec pairs and seek behavior. Prioritize WebM/VP9 and MOV/H.264 after the core cases. |

Extensions are hints. Probe the actual stream and decode a frame before reporting
support. Give a local diagnostic for missing media components, invalid streams,
DRM, unsupported profiles, resource limits or inaccessible paths. Never download
codecs or upload user files. See [technology choices](technology.md).

## Agreed trade-offs

- Keep manual pause, basic per-output coverage detection and the frame cap in the
  MVP. Defer exact coverage by multiple overlapping or translucent windows.
- Keep video silent in the MVP. Add optional audio and volume later with a policy
  for multiple simultaneous sound sources. Preserve independent display settings.
- Defer spanning across monitors, specialized HDR color handling and additional
  CPU architectures. Check normal desktop behavior with HDR enabled in the prototype.
- Keep a simple settings page, per-wallpaper controls and card actions. Decide
  sidebar, card appearance, context menu and other interaction details in stage 4.
- Prepare portable and installer packages for release, independent of MVP tests.
  No public builds or performance claims until [verification](verification.md).

## Acceptance and failure policy

The prototype must demonstrate independent playback, desktop safety and recovery
before UI work. An unavailable animation host is a visible compatibility failure,
never permission to place an ordinary window over the desktop. Preserve working
static options. A static-only prototype does not satisfy the MVP.
Numerical resource budgets and the tested Windows build list require measurements.
Record unsupported combinations explicitly before declaring support.
