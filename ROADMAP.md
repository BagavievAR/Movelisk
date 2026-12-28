# Movelisk roadmap

**Current stage - 1. Architecture and planning.** The design is under review.
No application build exists. Stage 0 established the repository and contribution
workflow. Dates, performance budgets and a first release number are open.

## Stage 1 review

Start with the [requirements and proposed MVP](docs/requirements.md). Review
[Windows integration](docs/windows-integration.md), [technology options](docs/technology.md),
[architecture](docs/architecture.md) and [verification](docs/verification.md).
The [accepted constraints](docs/decisions/0001-project-constraints.md) distinguish
prior decisions from recommendations.

Before starting stage 2, agree on the following points.

- Start with x64, extended displays, local images, animated GIF and silent
  MP4/H.264. Defer audio controls, spanning and broader format support.
- Use one wallpaper host and a separate on-demand UI. Start with JSON and
  revisit SQLite after measuring the catalog workload.
- Prototype Windows bindings, WIC, Media Foundation and Direct3D 11 first.
  Use only confirmed desktop layouts. Preserve existing settings on uncertainty.
- Evaluate iced first for the UI, with alternatives if the same workload
  exposes accessibility, memory, packaging or maintenance problems. Leave
  visual design to stage 4. Approve dependencies separately before integration.

## Milestones and proposed issues

These are candidate issue titles and acceptance conditions. Create them on
GitHub after scope review. Once filed, track task status in Issues and keep
only milestone outcomes and links here.

### [1. Architecture and Planning](https://github.com/BagavievAR/Movelisk/milestone/1)

| Proposed issue | Completion condition | Labels |
| --- | --- | --- |
| Agree on MVP behavior and format boundaries | Review the acceptance table and record scope changes. | documentation, needs discussion |
| Review Explorer integration and restoration risks | Define stop conditions for unsupported desktops and native image changes. | research, priority: critical |
| Select the host, media and UI evaluation strategy | Record approved choices and rejected alternatives with reasons. | architecture, licensing |
| Define the Windows verification matrix | Identify available machines, missing hardware and performance baselines. | testing, performance |

### [2. Development Environment](https://github.com/BagavievAR/Movelisk/milestone/2)

| Proposed issue | Completion condition | Labels |
| --- | --- | --- |
| Verify the stable Rust MSVC toolchain and Windows SDK | Document a reproducible Windows build from a clean checkout. | documentation, dependencies |
| Create the core and host workspace | Build and test a minimal workspace with the first reviewed lockfile. | architecture, testing |
| Audit the first dependency graph | Record versions, features, transitive licenses and required notices before adoption. | dependencies, licensing |
| Run formatting, Clippy, tests and builds on Windows | Verify CI against a pull request before making checks mandatory. | ci-cd, testing |

### [3. Technical Prototype](https://github.com/BagavievAR/Movelisk/milestone/3)

| Proposed issue | Completion condition | Labels |
| --- | --- | --- |
| Map active displays and reconcile hot-plug events | Complete trial A including a changed primary display and cloned output. | research, testing |
| Validate desktop placement and static restoration | Pass trials B and C with no input disruption or unintended system changes. | research, priority: critical |
| Measure H.264 playback, looping and fallback | Complete trial D with decoder evidence and a missing-component case. | performance, testing |
| Validate independent GIF and video sessions | Complete trial E including overlapping pause reasons. | testing, priority: high |
| Recover from Explorer restart and device loss | Pass trial F or document unsupported configurations and stop the affected path. | testing, priority: critical |
| Establish resource budgets from prototype measurements | Run trial G and publish comparable measurements and known limits. | performance, testing |

## Later stages

| Stage | Exit condition |
| --- | --- |
| 4. UI and UX Design | Approve the library, monitor picker and settings flows after the technical prototype passes. |
| 5. MVP | Verify all approved requirements, including offline use and per-display recovery. |
| 6. Performance and Stability | Review compatibility, fault handling and profiling against measured budgets. |
| 7. First Public Release | Audit licenses, installer and portable packages. Verify installation, update, rollback and release documentation. |

Keep changes small. Obtain approval before each new stage. Publish releases
using Semantic Versioning once the supported behavior is defined.
