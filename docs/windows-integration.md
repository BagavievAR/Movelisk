# Windows desktop integration

Design investigation for Movelisk. No shell behavior has been tested by this
project yet. The main release risk is reliable animation below desktop icons.

## What Windows documents

| Mechanism | Capability | Limit for Movelisk |
| --- | --- | --- |
| [IDesktopWallpaper](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-idesktopwallpaper) | Enumerate wallpaper targets, read configuration and manage images or slideshows. [SetWallpaper](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-idesktopwallpaper-setwallpaper) takes a monitor ID. | No video surface. [SetPosition](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-idesktopwallpaper-setposition) has no monitor argument. |
| [SystemParametersInfoW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow) | SPI_SETDESKWALLPAPER changes the system wallpaper. | No individual target parameter. Avoid global replacements and repeated image writes for animation. |
| [SetWindowPos](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos) and [GetDesktopWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getdesktopwindow) | Window ordering and the desktop handle. | HWND_BOTTOM gives no contract for a layer between icons and wallpaper. A borderless top-level window is unsuitable as a fallback. |
| [SetParent](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setparent) | Change a parent window. | Handle selection is outside this contract. The call does not fix child/popup styles. Cross-process parenting with mismatched DPI contexts can reset the child process's DPI awareness. |

### Stills and restoration

Use the documented image path when the desktop state can be restored. Prepare a
monitor-sized cached image with the requested crop, fit or centering using WIC.
Leave system positioning untouched. Verify exact placement for each compatible
mode and check neighboring displays. Never use a null target to guess a match.

1. Inspect the current image, position, slideshow status and all affected outputs.
   Require a verified recoverable configuration. Do not disturb span, Spotlight,
   slideshows, policy-managed settings or any unrecognized mode. A file path alone
   is insufficient proof that the original mode is a plain picture.
2. Persist a recovery record before the first change. Keep the original value
   across switches and record each intended replacement. Use distinct owned cache
   files, protect active files from eviction and verify the applied value.
3. On quit, clear or crash recovery, restore only if the current value still
   matches a recorded Movelisk image, the original is available and the target
   is unambiguous. Respect external changes. Keep unresolved records for retry.
4. If safe restoration or per-monitor placement cannot be demonstrated, show a
   still on a verified wallpaper surface with a single draw and redraw only on
   invalidation. If neither route works, preserve Windows settings and report it.

Test native state detection before enabling persistent writes. If detection is
unreliable, make the retained still surface the default and keep native writes
disabled for ambiguous cases. Compare idle GPU and VRAM use of both routes.

## What depends on Explorer internals

No reviewed Microsoft contract provides a general third-party video surface
behind desktop icons. Treat these observations as hypotheses. A [Lively
compatibility report](https://github.com/lively-community/lively/issues/2074)
describes changing desktop hierarchies. It is evidence of compatibility risk,
not a specification or source of implementation code.

| Observed family | What to investigate in stage 3 | Failure condition |
| --- | --- | --- |
| Traditional desktop | Locate Progman and the host containing SHELLDLL_DefView. Examine a separate WorkerW behind the icon host. | Multiple candidates, wrong process, wrong ordering or no safe target. |
| Raised desktop | Look for DefView and a wallpaper WorkerW under Progman. Evaluate a Movelisk child under the icon layer in that hierarchy. | No verified position between the icon and background layers, or DPI behavior changes. |
| No matching layout | In a controlled prototype only, evaluate the undocumented Progman message 0x052C with a bounded [SendMessageTimeoutW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendmessagetimeoutw), then enumerate again. | Unknown layout, timeout or mismatched session. Stop attempts and offer retry. |

Prefer read-only discovery first. Do not select the first WorkerW by name, rely
on a build-number switch, inject into Explorer, destroy shell windows, change
shell styles or require elevation. Never render over icons while probing.
An undocumented message can have side effects. Keep it optional and disabled
outside tested configurations until reviewed.

### Host lifecycle

- Create only Movelisk windows, hidden until validated. Verify ownership by the
  current interactive shell, parent chain, geometry and relative Z order. Use
  physical monitor bounds mapped into the actual parent client area, including
  negative desktop coordinates. Recheck after attaching and on layout changes.
- Use appropriate child styles, no activation and no independent taskbar entry.
  [Window styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles)
  alone do not prove input transparency. Exercise clicks, keyboard navigation and
  drag selection in the actual Explorer hierarchy.
- Treat host loss, monitor changes, failed presentation and shell restart as
  invalidations. Stop presenting, retire stale handles and callbacks, rediscover
  with bounded backoff and rebuild only current assignments. Never restart
  Explorer automatically. Surface a retry action when recovery fails.
- Listen for [TaskbarCreated](https://learn.microsoft.com/en-us/windows/win32/shell/taskbar)
  on a hidden top-level control window. Recreate the tray icon idempotently.
  This signal alone cannot prove that the wallpaper host is ready or unchanged.
- Verify with icons shown and hidden, Win+D, task view, virtual desktop switches,
  wallpaper/theme changes and Explorer restarts. A foreground or focus-stealing
  surface fails the experiment immediately.

## Mapping displays

1. Query active paths using [QueryDisplayConfig](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-querydisplayconfig).
   Retry buffer sizing on topology races. Group cloned sources. Reconcile source
   names with current monitor rectangles and target information with
   [monitor device paths](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/ns-wingdi-displayconfig_target_device_name).
2. Treat monitor numbers, rectangles and HMONITOR handles as transient. Keep a
   local display key and the last confirmed device path. Cross-check native
   wallpaper targets by identifier and geometry. Reject stale or ambiguous
   matches, especially with identical panels, docks or a changed GPU.
3. Use [per-monitor DPI awareness v2](https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows).
   Keep logical UI units separate from desktop pixels. Rebuild a fresh snapshot
   after coalescing display and DPI changes. Ignore results from older snapshots.
4. On disconnect retain intent, release playback resources and invalidate pending
   work. Never move a missing assignment to the new primary display by default.

## Pause signals

Use [session notifications](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsregistersessionnotification)
for lock and unlock. Use [power events](https://learn.microsoft.com/en-us/windows/win32/power/power-setting-guids)
for AC/battery and session display state. A session-wide display event does not
prove that any particular physical panel is asleep. Handle removal separately.

Use out-of-context [WinEvent notifications](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook)
for foreground, show, hide and relevant location changes. Coalesce before
evaluating visible non-minimized windows above the desktop. Exclude shell
surfaces, cloaked windows, known transparent overlays and the wallpaper windows.
Check [DWM frame bounds and cloaking](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmgetwindowattribute)
in consistent coordinates. Compare each output independently. A single known
opaque window covering the display is the first heuristic. Test borderless
games, taskbar work areas and windows spanning only part of another monitor.
On uncertainty keep playing unless another pause reason applies. Measure missed
events before adding any low-frequency reconciliation timer.
