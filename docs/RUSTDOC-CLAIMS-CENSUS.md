# Rustdoc claims census (first pass, 2026-12-27, at b816a24)

Scope: the crate-level `//!` text in `src/lib.rs` and the doc comments on the public items re-exported from it
(`diff`, `coalesce`, `Range`, `Scanner`, `ScanError`, `PageState`, `State`, `Region`, `Error`, `Mode`,
`fault_signals_blocked`). This is a first pass: only the rows marked CHECKED were read against source or a test.
Everything else in those comments is NOT CHECKED, not "fine".

| Claim (where) | Result | Evidence |
|---|---|---|
| "first real release pending" (`src/lib.rs:2`) | CHANGED (whether it was ever false is a judgement) | present in the published `.crate` files of 0.0.5, 0.0.9, 0.1.0, 0.1.1, 0.1.2, 0.1.20, 0.1.29 and 0.1.41 (0.0.0 has no `src` files); crates.io lists 9 versions, 0.1.41 newest (read 2026-12-27; control: serde max 1.0.230) |
| "Windows is not implemented yet" (`src/lib.rs:5`) | WRONG in 0.0.9 to 0.1.41, fixed | each of those 7 published `.crate` files has `src/sys/windows.rs` (98-99 lines, `VirtualProtect` x3, `AddVectoredExceptionHandler` x2) and the sentence; 0.0.5 has no `windows.rs`, so it was true there. Whether trapping worked on Windows in those versions was not tested |
| `diff` panics if the slices differ in length (`src/diff.rs:10-12`) | CHECKED | `diff.rs:17` asserts equal lengths; test `different_lengths_panic` expects the message |
| `PageState` methods are single atomic operations that never allocate, lock or spin (`src/page_state.rs:11`) | CHECKED for "single atomic operation" and "no spin" | every transition is one `compare_exchange` (`page_state.rs:60-102`); the only `loop`/`while`/`spin` hit in the file is this comment. Allocation and locking not searched for |
| `Region::disarm` reports whether the pages were unprotected (`src/region.rs:606`) | CHECKED | returns `Error::Os` when `sys::protect` fails (`region.rs:612-613`) |
| `Region::arm` does not look at the arming thread's mask (`src/region.rs:283`) | TRUE at b816a24 | the refusal is the held PR #73; if it merges this comment must change with it |

Not checked: `flush` "byte-exact", `flush_into`, `set_mode`, `rebaseline`, `apply_remote`, `Scanner`, `coalesce`,
`Range` and `Error` variants, the handler rules in the `region.rs` module comment. Each needs a named test or a
source read before it counts.
