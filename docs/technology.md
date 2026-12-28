# Movelisk technology evaluation

Research snapshot, 2026-12-28. Versions identify what the referenced release
pages showed during planning. They are not dependency pins. No libraries were
installed or approved. Verify the stable release, supported targets, maintenance
status, feature graph and actual license texts again before adoption.

## Platform

- Use [stable Rust](https://doc.rust-lang.org/stable/releases.html) (1.101.0 at
  review), Cargo, rustfmt and Clippy. Start with the
  [x86_64-pc-windows-msvc target](https://doc.rust-lang.org/rustc/platform-support.html).
  Establish a tested toolchain and Windows SDK baseline during stage 2.
- Prefer Microsoft's [windows-rs](https://github.com/microsoft/windows-rs)
  ([windows 0.101.0](https://docs.rs/crate/windows/0.101.0), MIT or Apache-2.0)
  for typed Win32 and COM bindings. Enable only necessary features. Compare
  lower-level windows-sys for isolated C APIs only if measured savings warrant
  more manual work. Neither removes COM threading, lifetime or unsafe obligations.
- Keep Windows 10 22H2 in the compatibility matrix. Normal
  [Windows 10 Home and Pro support](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro)
  ended in October 2025. Do not equate application compatibility with OS support.
  Check [Windows 11 lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-11-home-and-pro)
  at release and record the precise builds tested. Include 25H2 and 26H2 as
  planned targets and a 24H2-era shell for regression testing where available.

## Library UI comparison

The table describes engineering expectations. CPU, memory, startup latency and
package size remain unmeasured. Include runtime processes, font assets and
offline installation costs in every comparison.

| Candidate and upstream terms | UI, acceleration and DPI | Cost and maintenance | Recommendation |
| --- | --- | --- | --- |
| [iced 0.14.0](https://docs.rs/crate/iced/0.14.0), [MIT](https://github.com/iced-rs/iced) | Message-driven Rust UI suits display selection and settings. Compare [wgpu and tiny-skia](https://github.com/iced-rs/iced/blob/0.14.0/Cargo.toml). Test mixed-DPI scaling. | No web runtime. GPU setup and font caches may increase startup and memory. Validate grid virtualization, accessibility and API upgrades. | First candidate for the management UI. Benchmark after the host works. |
| [egui](https://docs.rs/crate/egui/latest) 0.38.1, [MIT or Apache-2.0](https://github.com/emilk/egui) | Immediate-mode layout, logical points and native GPU integration. Good for diagnostics. | Bound redraws, virtualize cards and test keyboard navigation, scaling and native appearance. [Upstream](https://docs.rs/egui/latest/egui/) flags breaking changes. | Compare if iced misses interaction or performance targets. |
| [Slint 1.19.1](https://docs.rs/crate/slint/1.19.1), [multiple terms](https://slint.dev/legal/royalty-free/) | Declarative styling and selectable rendering backends. Test fonts, DPI and GPU fallback. | Backend and bundled libraries affect size. The royalty-free desktop route has attribution conditions. Review distribution and contributor implications. | Technically viable. Requires explicit approval for nonstandard terms before integration. |
| [Tauri 2.13.1](https://docs.rs/crate/tauri/2.13.1), [MIT or Apache-2.0](https://github.com/tauri-apps/tauri) for core | CSS layout, browser scaling and web accessibility. Check GPU compositing and mixed DPI. | [WebView2 runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) and its processes count toward memory and offline deployment. Audit frontend packages and runtime redistribution. | Consider for complex UI only if measured benefits outweigh the added runtime and maintenance. |
| Native Win32, [Direct2D](https://learn.microsoft.com/en-us/windows/win32/direct2d/direct2d-overview) and DirectWrite | GPU-capable drawing, explicit DPI control. Standard controls for simple dialogs. | Avoids a separate UI runtime. Custom cards, accessibility, input, themes and localization require substantial Windows-specific work. | Use Win32 for the host and tray. Use native controls as a baseline for UI tests. |

Use the same visible grid, cached thumbnails, monitor picker and text samples
for UI trials. Check English and Russian, keyboard focus, screen reader labels,
theme changes, resize and moves between 100%, 150% and 200% displays. Compare
cold and warm launch, scroll frame times, memory after the UI exits and offline
package size. Reject any option that keeps the GUI alive for wallpaper playback.

## Media engine and renderer

| Approach | Benefits | Trade-offs and distribution review |
| --- | --- | --- |
| [Media Foundation asynchronous Source Reader](https://learn.microsoft.com/en-us/windows/win32/medfound/using-the-source-reader-in-asynchronous-mode) with Direct3D 11 | Explicit scheduling, frame caps, silent selection, thumbnails and suspension of reads. No bundled decoder for baseline system formats. | Own timing, color conversion, device loss, seek and recovery. Windows components, hardware and profiles vary. Preferred prototype. |
| [IMFMediaEngine](https://learn.microsoft.com/en-us/windows/win32/api/mfmediaengine/nn-mfmediaengine-imfmediaengine) | Higher-level playback, looping and audio controls. [Frame-server mode](https://learn.microsoft.com/en-us/windows/win32/api/mfmediaengine/nf-mfmediaengine-imfmediaengine-transfervideoframe) can transfer a frame to a surface. | Test timing, idle work, frame transfer and loop quality. Compare if Source Reader scheduling is too costly. |
| [libmpv](https://github.com/mpv-player/mpv/blob/master/Copyright) | Broad format coverage and established playback controls. | Native binaries, GPU interop and dependencies. GPL by default. An LGPL-oriented build flag alone cannot establish compliance. |
| [LibVLC](https://github.com/videolan/vlc/blob/master/include/vlc/libvlc.h) | Existing playback engine and plugins. Use the native API directly from Rust if selected. | LGPL terms for the library require review. Inspect actual plugins, codecs, DLLs and deployment size separately. |
| [FFmpeg](https://ffmpeg.org/legal.html) libraries | Fine-grained control over demuxing, decoding and conversion. | Requires scheduling and integration. LGPL baseline can change with GPL parts. Nonfree configurations may prevent redistribution. |
| [GStreamer](https://gstreamer.freedesktop.org/documentation/frequently-asked-questions/licensing.html) | Flexible pipelines and hardware plugins. | LGPL framework, per-plugin review, native discovery and packaging complexity. |

The last four choices need prior license approval. Assess linking, replacement
rights, notices, source availability, patches and patents for the actual build.
A separate process is not automatic license clearance. System codecs reduce the
set of shipped files without settling all patent or usage questions.

**Rendering proposal.** Try one D3D11 presentation surface per animated output
using [DXGI flip presentation](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/for-best-performance--use-dxgi-flip-model).
Measure presentation inside each Explorer layout. Do not assume independent
flip or a zero-copy path. Evaluate [DirectComposition](https://learn.microsoft.com/en-us/windows/win32/directcomp/directcomposition-portal)
if child surface composition fails. It does not discover a wallpaper layer.
[wgpu](https://github.com/gfx-rs/wgpu) can reduce graphics-specific code, but
verify interoperability and frame copies with Media Foundation before replacing
D3D11. The UI may use a different backend without sharing video textures.

## Media pipeline experiments

1. Probe local files. For JPEG, PNG, BMP and GIF use
   [Windows Imaging Component](https://learn.microsoft.com/en-us/windows/win32/wic/-wic-about-windows-imaging-codec).
   Decode static previews at bounded size. For GIF use
   [frame offsets, delays, transparency and disposal](https://learn.microsoft.com/en-us/windows/win32/wic/-wic-native-image-format-metadata-queries).
   Composite partial frames into a logical canvas, save the previous region
   when required and handle restore-to-background. Guard zero delays and
   oversized frames. Do not predecode an entire animation by default.
2. Check [container and decoder support separately](https://learn.microsoft.com/en-us/windows/win32/medfound/supported-media-formats-in-media-foundation).
   Start with [H.264](https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-decoder)
   in MP4. Test missing components on [Windows N](https://support.microsoft.com/en-us/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023).
   Keep still images available even if Media Foundation is missing. Load optional
   video facilities lazily and test process startup without the relevant DLLs.
3. Disable unused streams. Supply an IMFDXGIDeviceManager through
   [MF_SOURCE_READER_D3D_MANAGER](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-source-reader-d3d-manager).
   [Hardware transforms](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-readwrite-enable-hardware-transforms)
   alone do not enable DXVA. Verify decoder activity, sample residency and
   actual copies. Compare a bounded software fallback on the same media.
4. Schedule by media timestamps. Keep a short bounded queue, drop late output
   frames and sleep until data, a presentation deadline or a state event.
   Track color matrix, range and display aspect ratio. Compare GPU conversion
   against a CPU reference on an SDR test pattern.
5. For a loop or seek, stop reads and settle outstanding requests. When using
   [Flush](https://learn.microsoft.com/en-us/windows/win32/api/mfreadwrite/nf-mfreadwrite-imfsourcereader-flush),
   wait for OnFlush before [seeking](https://learn.microsoft.com/en-us/windows/win32/api/mfreadwrite/nf-mfreadwrite-imfsourcereader-setcurrentposition).
   Reject old-generation callbacks. Measure keyframe seek gaps before adding
   preroll or a second decoder.

## Adoption checklist

For each candidate record the exact artifact and source, target, enabled
features, build flags, transitive and build-time dependencies, native files and
assets. Review upstream grant and notices, commercial and closed-source rights,
and obligations for installer and portable distribution. Escalate unclear,
paid, restrictive or nonstandard terms before use. Start THIRD-PARTY-NOTICES.md
with the first dependency, then verify both packages before each release.
No dependency is added by this evaluation.
