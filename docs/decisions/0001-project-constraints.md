# 0001 - Rust, Windows and distribution constraints

**Status - accepted by the maintainer.** Recorded during stage 1 on 2026-12-28.

## Context

Movelisk should run in the background on Windows 10 and 11. The maintainer
prioritizes low idle cost, offline operation and the ability to distribute
free, paid and closed-source editions.

## Decision

Use stable Rust, Cargo, rustfmt, Clippy and Cargo tests. Target Windows first.
Keep unsafe code isolated and document its safety assumptions. Keep the public
project under [MIT](../../LICENSE). Prefer permissive components and evaluate
the exact dependency and asset set for each distribution before adoption.
Keep personal media on the user's machine. No network service is required.

## Consequences

Rust does not guarantee low CPU or memory use. Measure the complete application,
including native components and any UI runtime. Review Windows interop for
resource ownership, thread affinity and error handling. Review build options,
transitive dependencies, notices and codec terms before packaging.

The [stage 1 decision](0002-host-and-mvp.md) records the subsequent process
layout, storage and MVP choices and identifies the remaining experiments.
