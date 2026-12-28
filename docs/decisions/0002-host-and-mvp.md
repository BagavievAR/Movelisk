# 0002 - Playback host, UI lifetime and MVP scope

**Status - accepted on 2026-12-29.** This closes the stage 1 design review.
The [requirements](../requirements.md) define acceptance. The
[architecture](../architecture.md) describes the implementation plan.

## Context

Wallpaper playback must continue after the library closes. Display assignments
must survive reconnection without switching the wrong monitor. The idle cost
of a static image and the effect on games matter more than broad codec support.

## Decision

- Start with Windows 10 and 11 x64, extended desktops, JPEG, PNG, BMP, GIF and
  silent MP4/H.264 playback. Defer sound controls, additional formats, spanning
  and exact multi-window occlusion. Preserve the full MVP acceptance table.
- Use one host per interactive session. Give each output independent state,
  timing and pause reasons. Launch a separate library UI on demand. The host
  owns the tray, desktop integration and durable state.
- Start with versioned JSON, a separate recovery journal and regenerable
  thumbnails. Revisit SQLite if library measurements justify the added cost.
- Test WIC, Media Foundation and Direct3D 11 first. Prefer documented static
  image APIs when safe restoration is possible. Treat Explorer integration
  for animation as an experiment with explicit stop conditions.
- Evaluate iced first once the technical prototype passes. Final toolkit
  selection depends on measured UI behavior and a separate license review.

## Consequences

The UI can release its process resources on close. Local messaging and host
recovery add work. A fatal host failure can affect all displays. Consider
isolated workers only if failure tests justify their resource cost. A single
process would couple the library to playback, while a player per monitor
would duplicate resources before the cost has been measured.

This decision authorizes the design direction. It does not certify performance,
approve any third-party package or establish Windows build compatibility.
Revisit the relevant choices if the [prototype trials](../verification.md)
expose safety, reliability or resource problems.
