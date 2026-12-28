# Movelisk architecture

**[Accepted design](decisions/0002-host-and-mvp.md).** Use one event-driven wallpaper host per
interactive user session and a separate on-demand library UI. Build only the
host and a small test driver for the technical prototype. The UI toolkit is
independent of the wallpaper renderer.

## Process model

| Option | Benefit | Cost and failure domain |
| --- | --- | --- |
| One process for everything | Least plumbing, no IPC | UI dependencies may remain resident. A UI fault takes all players down. |
| One host plus an on-demand UI | Closing the UI releases its process resources. Keep shared devices, state and scheduling in the host. | Requires local messaging. A fatal decoder or host fault can stop all wallpaper sessions. |
| One player per display or file | Process-level fault containment | Duplicated runtimes, harder synchronization and more complex GPU resource ownership. Measure before adopting. |

**Decision - one host plus an on-demand UI.** Separate UI and playback lifetimes.
Do not start a dedicated player process per monitor by default. If a repeatable
native decoder crash compromises other displays, evaluate a bounded media worker
process before release. Process separation alone does not sandbox a decoder.

```text
Movelisk UI (on demand)                 Windows events
        | commands, snapshots                  |
        v                                      v
Movelisk host (session singleton, tray, control window)
        |
        +-- library and settings ---- local state, still thumbnails
        +-- display mapping --------- topology and shell integration
        +-- playback policy --------- global and per-output pause reasons
        |
        +-- output A ---------------- native image or retained still
        +-- output B ---------------- video reader -> scheduled presentation
        +-- output C ---------------- GIF compositor -> scheduled presentation
```

Arrows describe responsibilities. A separate Rust module does not imply a
thread, process or crate. No video frames or GPU handles cross the UI boundary.

## Source layout and responsibilities

| Path | Owns |
| --- | --- |
| `crates/movelisk-core/` | Platform-independent IDs, library rules, commands, snapshots, assignment and pause transitions. Unit tests use fake time and topology. |
| `crates/movelisk-host/` | Tray, process lifetime, command serialization, Windows notifications and recovery. |
| `crates/movelisk-host/src/platform/` | Narrow wrappers over COM, HWNDs, displays, shell discovery and desktop state. |
| `crates/movelisk-host/src/media/` | WIC, GIF composition, Media Foundation decoding, playback clocks and cancellation. |
| `crates/movelisk-host/src/render/` | Adapter resources, surfaces, scaling, presentation and device loss. |
| `crates/movelisk-host/src/storage/` | State migration, recovery records and regenerable preview cache. |
| `crates/movelisk-ui/` | Library and settings client. Introduce with the approved UI, not during the technical prototype. |
| `tests/` under the relevant crate | Integration tests. Keep synthetic fixtures generated or explicitly licensed. |

Use a Cargo workspace with shared policies. Keep the prototype driver in a
host example or test target. Do not create empty packages in anticipation of
future features. Split modules further only when their actual use warrants it.

## Commands, threads and data flow

- The host serializes changes to desired state. The UI requests a snapshot,
  submits commands such as Import, Assign, Relink, Pause, Clear and Quit, and
  consumes results keyed by request ID and revision. Reconnect by reading a
  fresh snapshot. Closing the UI never sends Quit.
- Prototype with in-process commands. For the separate UI, use a local Windows
  named pipe restricted to the current logon session and reject remote clients.
  Apply an explicit [logon SID access policy](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights).
  Validate peer, version, lengths, IDs and paths. Bound messages, handle version
  mismatches and reject stale edits. No shell command execution or network port.
- The host owns the tray and desktop windows on a message-pumping thread. Keep
  potentially blocking file, COM and media work off that loop. Initialize COM on
  each participating thread with the appropriate apartment. Do not transfer raw
  apartment-bound interfaces between threads. Own and release each registration.
- Keep a bounded, cancellable pool for probes and thumbnail generation. Limit
  decoded dimensions, bytes, queue lengths and concurrent work. Prioritize visible
  previews. Suspend preview work when the library closes.
- Reuse device resources per compatible adapter. Serialize immediate context
  use and coordinate decoder access. Avoid holding shared locks across Present,
  shell calls or callbacks. A single slow swap chain must not stall other outputs.
  Schedule from presentation timestamps and readiness events. Verify different
  refresh rates and cross-adapter behavior before enabling sharing across outputs.

## State model and failure handling

Keep desired assignments separate from runtime state. An assignment stores an
item ID, fit mode, frame limit and enabled flag. Each active output also holds
a generation, current surface, clock, observed status and a set of pause reasons.
Use the same model for a single monitor and "apply to all".

| Event | Transition and invariant |
| --- | --- |
| Apply a new item | Validate the source, prepare the first frame and recheck display generation. Commit the swap only on success. A stale completion cannot resurrect a removed assignment. |
| Apply to all | Take one topology snapshot and return per-output success or failure. Keep the previous item on a failed output. |
| First pause reason | Freeze the media clock, stop scheduling reads and presents, settle or discard in-flight work and retain the last frame where useful. |
| Resume request | Remove only that reason. Rebase timestamps and resume only if enabled, attached, available and no other reason remains. Do not replay accumulated time. |
| End of stream | Keep the last frame while seeking, start a new timestamp epoch and present the first ready frame. Bound failures and report an unloopable file. |
| Source disappears | Keep the assignment pending, stop the failed player and allow relinking. Avoid repeated opens in a tight loop. |
| Host window or device lost | Invalidate outstanding work and release affected resources. Rediscover the shell or recreate the adapter and surfaces, then reapply current intent once. |
| Quit | Stop accepting commands, cancel work, detach owned windows, reconcile native changes, persist state and release resources. Preserve recovery records for unresolved changes. |

The operating-system boundary and recovery rules are detailed in
[Windows integration](windows-integration.md). No fallback may activate a
wallpaper as an ordinary foreground window.

## Durable state

Start with a versioned JSON document for a modest library and a separate durable
recovery journal for native wallpaper changes. The host is the only writer.
Keep data in the user's local application data directory. A portable binary
must work from a read-only folder. Decide on optional beside-the-executable
storage separately before packaging.

| Record | Key fields |
| --- | --- |
| Library item | Stable ID, user-visible name, original Windows path, detected kind, source size and modification time. Preserve native path round trips. |
| Display binding | Local ID, last verified identity hints, assignment, presentation preferences and last known layout. Never persist HWNDs or enumeration indices as keys. |
| Preferences | Schema version, locale, theme, startup choice, pause policy and default frame limit. |
| Derived cache | Bounded disk thumbnails keyed by item, source fingerprint, dimensions and decoder version. Rebuild stale entries. Keep recovery-critical images separate. |

Write a validated replacement in the same directory, flush and close, then
replace the old document with backup handling. Handle first creation separately.
Test interrupted writes and [replacement errors](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew).
Preserve invalid or newer schemas and offer recovery without overwriting them.
Never commit runtime data, delete original media or store it inside the catalog.

Compare JSON against [SQLite](https://www.sqlite.org/copyright.html) with the
same import, search and mutation workload. JSON simplifies inspection and avoids
a database engine. Whole-document rewrites and startup parsing can dominate for
large catalogs. Move the catalog to SQLite if measured latency, memory or
transaction requirements justify its engine, bindings and migration burden.
Keep settings simple. The choice does not preapprove a serializer or driver.
