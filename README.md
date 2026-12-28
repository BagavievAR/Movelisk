# Movelisk

Movelisk is a free, open-source wallpaper manager planned for Windows 10 and 11.
The goal is to let you choose a different wallpaper for each monitor while
keeping resource use and power consumption low.

**Status - Stage 2, development environment.** The Rust workspace builds a
command-line host for development. It cannot apply wallpapers yet. Performance
has not been measured.

See the [Windows build guide](docs/development.md) to compile the host, run the
tests and check the development version.

## Planned features

- Import local images, animated GIFs and videos into a library with cached previews.
- Pick a monitor and apply a wallpaper, or use the same wallpaper on every display.
- Loop animated wallpapers behind desktop icons, with sound off by default.
- Pause playback on individual displays when a full-screen game covers the desktop.
- Restore monitor assignments when displays reconnect.

Movelisk is intended to work offline without accounts, ads or telemetry.

## Engineering goals

Movelisk uses stable Rust and Cargo. Static wallpapers should require almost
no background work. Paused animations should stop decoding and drawing frames.
We will measure resource use on Windows before setting performance targets.

The [roadmap](ROADMAP.md) links the [MVP requirements](docs/requirements.md),
[architecture](docs/architecture.md) and [verification plan](docs/verification.md).
The [design decision](docs/decisions/0002-host-and-mvp.md) separates the
background host from the library UI so they can run independently.

## License

Movelisk is licensed under the [MIT License](LICENSE).
