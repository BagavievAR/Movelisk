# Building Movelisk on Windows

Use a regular PowerShell terminal in the workspace root. This stage provides a
command-line host for build verification. It does not change Windows settings,
start a background service or apply wallpapers.

## Prepare the environment

1. Install the [MSVC prerequisites](https://rust-lang.github.io/rustup/installation/windows-msvc.html)
   through Visual Studio Installer. Select Desktop development with C++, including
   x64 MSVC tools and a Windows SDK. The full Visual Studio IDE is optional.
2. Install [rustup for Windows x64](https://rust-lang.org/tools/install/) with the
   MSVC host. Open a new PowerShell window so it picks up the Cargo bin directory.
3. Run the following commands at the root of the checkout. The first use may
   download the toolchain and components from [rust-toolchain.toml](../rust-toolchain.toml).

```powershell
rustup show active-toolchain
rustc -Vv
cargo -V
```

Expect Rust 1.101.0, Cargo 1.101.0 and host `x86_64-pc-windows-msvc`.
The pinned [stable compiler](https://doc.rust-lang.org/stable/releases.html),
rustfmt and Clippy are selected by [rustup](https://rust-lang.github.io/rustup/overrides.html).
Review the pin with each toolchain update. Check local overrides if the active
toolchain differs. If linking fails, check the x64 tools and SDK first.

## Build and verify

| PowerShell command | Expected result |
| --- | --- |
| `cargo fmt --all -- --check` | No formatting differences. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | All targets lint cleanly. |
| `cargo test --workspace --locked` | CLI tests launch the host and verify version, usage and invalid arguments. |
| `cargo build --workspace --locked` | A debug executable appears under `target/debug/`. |
| `cargo build --workspace --release --locked` | An optimized executable appears under `target/release/`. |
| `.\target\release\movelisk-host.exe --version` | Prints `Movelisk 0.1.0-dev` and exits successfully. |

Use `--offline` alongside `--locked` on Cargo build, test and Clippy commands to
repeat these checks without network access after toolchain setup. The current
workspace has no external Cargo packages. The version is a development identifier.

## Scope and dependencies

The [core](../crates/movelisk-core/src/lib.rs) supplies shared definitions and
forbids unsafe code. The [host](../crates/movelisk-host/src/main.rs) owns the
executable entry point. New Windows APIs belong in narrow host modules as the
prototype needs them. UI, playback and rendering remain future work.

Run `cargo tree --workspace --locked --target all --all-features --edges normal,build,dev`
to inspect the Rust dependency graph across platforms. The host currently uses
only the local core crate. Review manifests, enabled features and Cargo.lock as a
unit before adding dependencies. Audit native binaries and assets separately.
Maintain [third-party notices](../THIRD-PARTY-NOTICES.md) as the graph evolves.

## Windows CI

The [workflow](../.github/workflows/windows.yml) checks pull requests targeting
main and pushes to main on a [Windows x64 runner](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).
It also supports manual runs. The job has read-only repository access. It checks
formatting, linting, tests, release compilation and executable startup without
uploading artifacts. Verify a real pull request run before requiring this check.

Hosted CI does not verify interactive Explorer behavior or hardware decoding.
Follow the [verification plan](verification.md) for those tests.
