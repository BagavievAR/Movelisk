# Movelisk verification plan

No measurements have been taken. These are proposed experiments, not performance
claims. Run technical trials with a small host and test driver before building
the management UI. Use a disposable user profile for desktop recovery tests.
Keep personal media, traces and device identifiers out of the repository.

## Prototype sequence and stop conditions

| Trial | Procedure | Required evidence |
| --- | --- | --- |
| A. Inventory | On Windows 10 and 11, compare enumerated outputs against Settings. Place one display left of the primary, use mixed DPI, rotate a display and switch extended/duplicate modes. | Correct pixel bounds, no swapped assignments, no separate promises for clones. |
| B. Desktop host | Start with read-only shell discovery, then show a diagnostic still on a verified target. Toggle icons, Win+D and virtual desktops. Drag-select, right-click, open an icon, use the taskbar and Alt+Tab. | No activation, input capture, icons hidden by the wallpaper or extra task entry. Hide the target on any violation. |
| C. Static state | Record original settings. Try distinct images on A and B in each fit mode. Change B externally and quit. Repeat after interruption, disconnect and with a slideshow or span enabled. | No unintended change on B. Recover owned state only. Unknown configurations remain untouched. Compare native and single-draw fallback. |
| D. Video | Loop a local SDR 1080p H.264 MP4 with known frame timestamps. Measure ten boundaries. Repeat with hardware decoding unavailable, a corrupt stream and missing media components. | No sound, no busy loop, no intentional black frame, time to first frame and boundary gaps recorded. Other displays remain usable. |
| E. Independence | A shows a still, B a video and C a GIF if available. On two displays repeat with video plus GIF. Cover B, pause it manually, lock/unlock, uncover it and resume manually. | A remains static. C continues while only B is covered. Unlock does not clear manual pause. Compare with opposite assignments. |
| F. Recovery | During playback restart Windows Explorer from Task Manager on a test profile. Reconnect a display, change scale, sleep and wake. Simulate device loss using the test driver. | Exactly one tray icon and one active session per assigned independent output. No stale surfaces or repeated retries after failure. |
| G. Resource lifetime | Repeat switches, pause cycles and UI open/close when available. Run an extended playback session. Quit normally and simulate an interrupted host in a controlled test. | Compare resource trends and desktop recovery. UI resources go away on close. No continuing playback or desktop takeover after quit. |

Record Windows build, observed layout, outcome and remediation for each cell.
A failure in desktop safety, identity or restoration blocks the affected path.
An unverified layout must be reported as such. If only a subset of machines is
available, list the untested configurations rather than extrapolating.

### Two-display starting point

Start with two extended 1920 x 1080 outputs side by side. Keep the primary
display on the left for the first run. Reverse the assignments after each case.

| Left | Right | Action and expected observation |
| --- | --- | --- |
| Image | MP4 | Cover the video with a borderless window. Only video work stops. Check the image after uncovering. |
| MP4 | GIF | Pause the video, lock and unlock. GIF resumes and the video stays paused. |
| GIF | Image | Change the image framing. GIF timing and the original source files stay unchanged. |
| MP4 | Same MP4 | Pause only one display. The other timeline keeps advancing even if decoded resources are shared. |

Then move the secondary display to the left in Windows settings for a negative
origin test. Record and restore the original layout after the test. A pair of
displays cannot certify three simultaneous independent sessions. Keep that
case, mixed refresh rates, different adapters and a battery-powered device
as separate verification items.

### Coverage beyond the prototype

| Requirements | Earliest complete check |
| --- | --- |
| LIB-1, LIB-2, LIB-3 | Stage 5. Import a mixed batch via both entry points, rename, restart, move, relink and remove. Compare source bytes before and after. |
| OUT-1, OUT-2, OUT-3, OUT-4 | Stage 5. Repeat trials A and E from the picker. Verify selection, active markers, per-display errors and assignment persistence. |
| PLAY-1, PLAY-2, PLAY-3 | Stage 5. Repeat C through E with all four scaling modes and a frame limit below the source rate. Compare elapsed time and media time. |
| WIN-1, WIN-2, WIN-3 | Stage 5. Repeat B, F and G with tray, UI and opt-in sign-in launch. Verify disabling autostart and quitting separately. |
| PWR-1, PWR-2 | Stage 5. Repeat E while changing AC power and display state. Check that clearing one reason never overrides another. |
| UI-1 | Stage 5. Exercise both languages and themes, keyboard-only navigation and mixed-DPI transitions. |

## Repeatable measurements

1. Record OS build, CPU, GPU and driver, power plan and source, display layout,
   refresh rates, DPI, resolution, HDR, media properties, build profile and commit.
   Use the same release build, fixed local assets and an otherwise idle desktop.
2. Use a Windows wallpaper with Movelisk stopped as the baseline. Compare an
   empty host, static image, playing video, GIF, mixed displays, manually paused,
   fully covered, locked, session display off and battery scenarios. Repeat with
   UI open and closed when available. Keep monitor and power settings matched.
3. For each stable scenario start with a 30-second warm-up, 120-second sample
   and three runs. Alternate baseline and test order. Report per-run medians,
   p95 and peaks, plus delta against the paired baseline. Investigate noise
   before setting thresholds. These durations are test parameters only.
4. Separate transition cost from steady state. Record timestamps for launch,
   first correct frame, tray readiness, pause, last decoded sample, last present,
   recovery and quit. For loops compare last-to-first present interval with
   normal adjacent frames. Log dropped frames and read, decode and present counts.
5. Check graphics traces for work shifted to the compositor or decoder. Sum
   CPU across Movelisk processes, but report system effects separately. Avoid
   double-counting shared memory. Log hardware decode as unconfirmed if evidence
   is inconclusive.

| Metric | Measurement |
| --- | --- |
| CPU and wake-ups | [WPR](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/windows-performance-recorder) and [WPA](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/windows-performance-analyzer) traces for CPU time, waits and periodic wake-ups. State whether CPU percentages are normalized across cores. |
| RAM and handles | Private working set, private committed bytes, handle and thread counts. Compare after warm-up, after repeated transitions and after UI exit. |
| GPU | Record video decode, copy, video processing and 3D engines per adapter. Compare host and compositor activity. Do not sum unrelated engine percentages. |
| VRAM | Record local and non-local usage and budget per adapter via [DXGI](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-queryvideomemoryinfo). Distinguish shared memory on integrated GPUs from dedicated VRAM. |
| Energy | For a longer fixed interval compare battery energy loss or external meter readings at fixed brightness and load. Report instrument and duration. If unavailable, report no measurement. |
| Games | Replay the same benchmark with Movelisk stopped, active and automatically paused. Use [PresentMon](https://github.com/GameTechDev/PresentMon) frame times, p95/p99, dropped frames and average FPS. Check the game display and any still-visible second output separately. |
| Startup and distribution | Separate cold and warm starts. Measure process launch to first frame and UI readiness, compressed download, installed size and any required runtime. |

### Initial pass criteria

- No continuous app-driven presentation or decode on settled static or paused
  outputs. Count genuine invalidation redraws separately. No high-rate timer
  when nothing needs rendering.
- Repeat at least 50 assignment switches, then sample a two-hour soak with
  the same content. Investigate sustained growth in memory, handles, threads
  or GPU allocation after warm-up. A single clean run cannot establish leak freedom.
- Publish a small table of baseline, result, delta, configuration and limitations.
  Set CPU, RAM, GPU, VRAM and game impact budgets only after reviewing results.

## Automated checks as code becomes available

- Stage 2: Windows CI runs formatting, Clippy, workspace tests and builds.
  Use locked dependencies after the first reviewed lockfile is committed.
- Unit tests: fit math and clipping, negative coordinates, duplicate panels,
  stale generations, overlapping pause reasons, timestamp reset and GIF disposal.
- Storage tests: paths with non-ASCII characters, moved files, removal without
  deleting originals, truncated JSON, failed writes and migration rollback.
- Integration tests: fake clock, missing decoder, canceled thumbnail requests,
  display removal during apply and shell loss during recovery. Use real interactive
  Windows sessions for desktop, input, display and performance sign-off.
