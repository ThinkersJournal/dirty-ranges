# Changelog

## Unreleased

- Test only. New `tests/conformance_chain.rs` (Unix): a handler installed before the first `Region::arm` still runs for a fault outside every region, and the region keeps tracking afterwards. Known-bad: with the `chain` call removed the test exits 3 and names itself. Run on Linux x86_64 under WSL; other targets come from CI. ROADMAP row 33.
- Tooling and docs. New `tools/check-readme-runs.py`: checks the run and job ids the README cites exist on GitHub, that a cited commit matches the run's head SHA, and that the README's "Re-read" job counts equal the jobs lists. README now names the run beside three job ids that had none. Known-bad checks recorded in ROADMAP row 30; no Rust change.
- Docs only. ROADMAP row 36 records a read of the Linux `signal-safety(7)` list: it names `write` and does not name `mprotect`. Whether `mprotect` is async-signal-safe on the other tested OSes is still NOT DONE, and no claim is made.
- Test only. ROADMAP row 35: `straddling_multi_byte_stores_are_never_lost_across_the_flush_window` (and its control) check that 8-byte stores crossing a page boundary are never lost to a concurrent flush. The earlier racing-store test stores single bytes; that both halves of a straddling store arrive in the same flush is not claimed.
- Docs only. The crate-level rustdoc no longer says "first real release pending", and now says that `Region` traps page faults on Unix and Windows and points to the README table for what is tested. The crate page of 0.1.0 through 0.1.41 said "first real release pending" and "Windows is not implemented yet"; the first was incorrect because those are published releases, and the second was incorrect for 0.0.9 through 0.1.41, which contain `src/sys/windows.rs` (`VirtualProtect` and a vectored exception handler). The earlier 0.0.x pages said the first sentence before any 0.1 release; whether that was true then is not claimed.

## 0.1.66 - 2026-12-27 (allocated by pm-assist; docs and tests, not breaking)

- Docs only. `docs/README-CLAIMS-CENSUS.md` lists each README claim with its test, CI job or named reason, and the gaps found (draft; no code changed). New unit test `armed_pages_is_the_smaller_of_the_pages_and_half_the_pool` names the `armed_pages` claim (it was only asserted inside other tests). New test `tests/scanner_has_no_os_dependency.rs` pins the README claim that `Scanner` has no OS dependency: a textual check of `scan.rs`, `diff.rs` and `range.rs` for OS APIs, OS-gated items and `unsafe`, with a positive control. README: the stale "macOS CI note ... Not yet investigated" now says the hang recurred, points at ROADMAP rows 14 and 28 and issue #55, and says the cause is UNKNOWN. README: the ThreadSanitizer sentence now says TSan is not run in CI and the race claim is UNVERIFIED (no job or run behind it), instead of stating it as a result. README Platform support: a "Re-read at `main` `dc332f9`" paragraph names the current runs (ci.yml 51471498301 attempt 2, bsd.yml 51471497664, qemu-64k.yml 51899938286, sanitizers.yml 51772060838) with job counts from their jobs lists; the older run ids in the rows stay as the first evidence. README Known limits, from reader-trial round 1: the blocked-signal sentence now says the Linux kill is tested (test named) and that the macOS `SIGKILL` was the spike's, not this crate's CI; a new README section "Using `Region`" (signature, two-buffer note, alias, which version is described, the handler's message) answers `pool_pages`, `alias`, the `ptr` contract, the `flush` return type, `Error` variants, `Send`/`Sync`, Windows and crates.io from the source; the `macos-15-intel` hang is placed in the manual hunt workflow, not `ci.yml`; Miri, `flush` merging and the EFAULT claim name their job, test or absence of one. Not breaking. README reader trial stopped at round 3, not converged (real-open 18, 19, 34); the README answers the items that source answers, with file:line; ROADMAP rows 31 to 37 hold the items that need a run. The earlier README wording ("the three `tests/conformance_map_count.rs` cases ... on 32-bit they print \"case NOT RUN on this host\"") was incorrect; it now says only `exhausting_the_map_count_aborts_loudly` does and the other two pass (run 51992801481, i686 job 160754713963).

## 0.1.65

- Docs only. ROADMAP row 28 records hunt run 51235006992 at 3adafb7: in both hung `macos-15-intel` rounds SIGSEGV and SIGBUS were already blocked at the first line of the child's test code (the libtest-spawned test thread), not set by this crate's test code; passing rounds show them unblocked at every point. What blocks them, and why only on some thread starts, is not known. Not breaking.

## 0.1.64

- Test and diagnostic only (conformance builds; no change to a normal build). A conformance child prints `CHILD MASK row 28` (whether SIGSEGV and SIGBUS are blocked) at the first line of its test code and again just before the test body, and the `ARM MASK` line adds the thread name. Why: run 50719034308 at f3c1c0b gave the control for the 0.1.61 reading: passing rounds print blocked false for both signals and the hung round of each hung case prints true for both, so a blocked fault signal on the arming thread goes with the hang. These lines place where the mask turns true (child entry, after the watchdog thread is spawned, or at arm). Not breaking. Version proposed; the PM allocates.

## 0.1.63

- Test and diagnostic only (conformance builds; no change to a normal build). The parent of a conformance child echoes the child's `ARM MASK row 28` line to its own stderr for every outcome. In hunt run 50568880106 (0.1.62) only hung cases showed a mask line, because a passing child's output is dropped, so the control meant to read the hung mask against passing rounds produced none for the `controls::` cases. Not breaking. Version proposed; the PM allocates.

## 0.1.62

- Test and diagnostic only (conformance builds; no change to a normal build). A conformance child prints `ARM MASK row 28` at every arm: whether SIGSEGV and SIGBUS are blocked on the arming thread. This is the control for the 0.1.61 watchdog line: run 50522408687 showed both blocked on a hung `errno_restore_control`, and without the mask of the rounds that pass it is not known whether that is the hang or the normal state. Not breaking. Version proposed; the PM allocates.

## 0.1.61

- Test and diagnostic only (conformance builds; no change to a normal build). The child watchdog dump (0.1.60) also prints the SIGSEGV and SIGBUS actions installed in the child and whether the arming thread had either signal blocked. Why: hunt run 50206267835 at fb07972 read against the row 28 prediction: on `macos-15-intel` both `errno_restore_control` (included variant, round 27) and the row 55 case (excluded variant, round 11) stop with the page read-only and every handler counter 0, so the store never reached the handler. Whether the signal action or the thread mask explains that is not known. Not breaking. Version proposed; the PM allocates.

## 0.1.60

- Test and diagnostic only (conformance builds; no change to a normal build). New hang found by the macOS hang hunt (run 50175414650): `controls::errno_restore_control` hangs on `macos-15-intel` (x86_64), twice in 126 rounds, one writer thread 100% in `Mapped::store` and no flush running, so the row 55 livelock does not need a racing flusher. Every child case with a limit of 60 s or more (not the blocked-signal write, which hangs by design) now gets a watchdog that, 15 s before the parent would kill it, prints the handler counters and the OS protection of each page of the last armed mapping and aborts. Not breaking. Version proposed, PM allocates.

## 0.1.59

- Docs only: ROADMAP row 7 records that the 0.0.4, 0.1.3 and 0.1.21 mutation counts do not state `--jobs` or the target dir (local runs: default per-worktree target; CI weekly: `-j 1`). CI only: `macos-hang-hunt.yml` runs two variants on `macos-latest` and `macos-15-intel`: `excluded` (skips the blocked-signal case, which hangs to its 90 s limit every round; run 50142938174 hit the 120-minute timeout at round 62) and `included` (the real test set, fewer rounds). New ROADMAP row 27 for that hang. A clean `excluded` count says nothing about a run that includes the case. Not breaking. Version proposed, PM allocates.

## 0.1.58

- Test and diagnostic only (conformance builds, `--cfg dirty_ranges_conformance`; no change to a normal build). ROADMAP row 55 (macOS `flush_without_reprotect_loses_updates_control` hang), fourth diagnostic: per-page handler counters (faults, captures, dirty-resumes, flush claims) and a watchdog in `hammer_the_flush_window` that, when a round runs 20 s past its length, prints each writer's stores begun and current offset, each page's Region state beside the protection the OS reports for it (macOS `mach_vm_region`, Linux `/proc/self/maps`), then aborts. Not breaking. Version proposed, PM allocates (0.1.57 is #64).

## 0.1.57

- Docs only: README table cell for `i686-unknown-linux-gnu` read RED; it has been green since 0.1.50 (typed skip of the map-count cases on 32-bit). Version proposed, PM allocates; not breaking.

## 0.1.56

- CI: the `deny` job's cargo-deny action is repinned to the composite action's fixed defaults (`--all-features`, the Docker action's argument order).

## 0.1.55

- CI: the `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (no Docker Hub pull).

## 0.1.54
- Test only. New lib unit test `flush_into_appends_to_the_buffer_and_leaves_nothing_pending`: the weekly cargo-mutants run (`--lib` only) missed `Region::flush_into -> ()` because its only test lives in `tests/`, putting the run at 14 missed against the limit of 13 (run 49409817076). Removed a records-only docs file and neutral-ised two CHANGELOG lines. No behaviour change; not breaking. Version proposed, PM allocates.

## 0.1.53
- CI only: portfolio workflow pin ee9c3950 (0.9.24) moved to coderipper 467fd259 (0.48.1), dirty-ranges#60. No code change; not breaking. Allocated by pm-assist.

## 0.1.52
- **Additive API.** `Region::flush_into(&mut Vec<Range>)` appends the ranges of a flush to a caller-owned buffer (existing contents untouched; this flush's ranges are sorted and coalesced among themselves), so a caller that reuses a buffer pays no allocation per flush. `flush()` is unchanged in behaviour (now a wrapper over the same code). ROADMAP row 18: the consumer (`commy-sdk-rust`) answered that `flush() -> Vec<Range>` does not matter to them and named `flush_into` as the shape they would take; no breaking change. New test `flush_into_appends_and_matches_flush`.
- **Diagnostic (ROADMAP #55, `--cfg dirty_ranges_conformance` builds only):** the handler's wait on a `Copying`/`Flushing` page aborts after 2e9 spins, printing the page, state, `valid` and `current`, so a third macOS control hang names who loops instead of timing out silently. No effect on normal builds.

## 0.1.51
- Docs only. ROADMAP row 26 marked DONE (i686 job green on main after #57); row 14 and #55 record the second macOS `flush_without_reprotect_loses_updates_control` hang (run 44582864129). No `src/` change.

## 0.1.50
- Tests only. **Fix for ROADMAP row 26:** on a 32-bit process `fill_to_headroom` no longer tries to fill a `vm.max_map_count` whose one-page mappings need more than 2 GiB of address space; it prints "case NOT RUN on this host" with the reason and returns, as it already did above `MAX_FILLABLE` (no `#[ignore]`). The diagnostic showed why the job went red on the ubuntu-26.04 image: `max_map_count 1048576`, 32-bit, `mmap` ENOMEM at `VmSize 4193208 kB` (run 44566821816). Diagnostic part: `tests/conformance_map_count.rs`: when the fill `mmap` fails the panic now says why (errno, `max_map_count`, pointer width, the `Vm*` lines of `/proc/self/status`; not the mapping count, because reading `/proc/self/maps` itself failed with `OutOfMemory` in the first CI run, run 44565234005) instead of a bare `0xffffffff != 0xffffffff`. Diagnostic for ROADMAP row 26 (i686 Linux CI red on the ubuntu-26.04 image); no behaviour change and the case still fails there until row 26 is fixed. Compiled for `x86_64-unknown-linux-gnu` locally; not run on Linux. No `src/` change.

## 0.1.49
- Docs only. ROADMAP row 26 (i686 Linux CI red on the `ubuntu-26.04` image, diagnosis and a dated deadline) and the README platform table no longer claims `i686-unknown-linux-gnu` TESTED while it is red. No `src/` change.

## 0.1.48
- Tests and docs. New `tests/conformance_registry.rs` fills the 64-region registry, asserts the 65th `Region::arm` is `Error::RegistryFull` and that a freed slot can be armed again; it runs in its own process because the registry is process-wide. Control: with `MAX_REGIONS` mutated to 65 the test fails. README "at most 64 regions" is now TESTED (it had no test; the one `RegistryFull` test checked only the message). No `src/` change.

## 0.1.47
- Bench only. `benches/perf.rs` gains the bare re-protect measurement (the OS call alone, no twin copy or range building), closing the open half of ROADMAP row 19. No `src/` change.

## 0.1.46
- Docs only. A records-only document was added or updated; it is no longer in this repository. No `src/` change.

## 0.1.45
- Docs only. A records-only document was added or updated; it is no longer in this repository. No `src/` change.

## 0.1.44
- Docs only. PM rulings of 2026-10-25 recorded in ROADMAP: row 17 (`serde`) struck and dropped from the DESIGN sketch, row 23 won't-build, row 20 remainder deferred, row 25 no publish and the 1.0 gate stated (the stale crates.io 0.1.20 text corrected to 0.1.41). Row 18 stays open pending `commy-sdk-rust`. No `src/` change.

## 0.1.43
- Benches only. New `benches/perf.rs` (`cargo bench --bench perf`, plain `std::time`, no new dependency): `diff` throughput, `Scanner::scan` of 128 MiB, fault cost per first store to a clean page, and `flush` of 1024 dirty pages. Measured numbers are in ROADMAP row 19; no target is claimed. No `src/` change.

## 0.1.42
- Tests and CI (Linux). New `sanitizers.yml` (nightly, manual, and on a pull request touching it) runs the whole suite under AddressSanitizer, whose own SIGSEGV handler sits at the end of the chain (ours, the test's stand-in, ASan). New `cfg(dirty_ranges_sanitizer)`: the two chain cases then expect ASan's "Sanitizer: SEGV" report instead of a signal death, and `tests/conformance_map_count.rs` is compiled out (the sanitizer's shadow memory and allocator use mappings of their own). A control step shows the chain cases fail without the cfg. ThreadSanitizer is not gated: it reports every store against the handler's page copy as a race and `stores_racing_the_flush_window_are_never_lost` sees too few racing flushes under its slowdown. No `src/` change. ROADMAP row 21 sanitizers done.
## 0.1.41
- Tests and CI (Linux). New `test-tmpfs` job runs the whole suite with `TMPDIR=/dev/shm`, so every mapped file lives on tmpfs; new `tests/conformance_tmpfs.rs` checks the temp directory really is tmpfs (`statfs`) and runs the arm / dirty / flush cycle on a mapping from it. ROADMAP row 20 (tmpfs) done; `/mnt/c` under WSL2 stays open (no hosted runner has it).

## 0.1.40
- CI only. New `unsupported-target` job: `cargo check --target wasm32-unknown-unknown --all-features` builds (the scanner and `diff` only), and a probe crate that names `dirty_ranges::Region` fails to compile there, so an unsupported target is a compile error, never a silent no-op. ROADMAP row 22 done. (0.1.39 is #45, the QEMU 64 KiB job.)

## 0.1.39
- CI only. New `qemu-64k.yml` (manual, and on a pull request touching it) boots an Ubuntu arm64 64 KiB-page kernel (`generic-64k`; Debian ships none) under QEMU system emulation (`-cpu neoverse-n1`) on `ubuntu-24.04-arm` and runs the suite inside; it fails unless the guest log shows `getconf PAGESIZE = 65536` and `failed=0`. README: Linux with 64 KiB pages is now TESTED under emulation (functional only, not hardware; run 40165909272 at 9608c7a). Not a required check. Board 276, decision B.

## 0.1.38
- Docs only. `docs/DESIGN.md` now matches the code (ROADMAP rows 15 and 16): status no longer "draft, pre-implementation", the API block shows `arm`/`apply_remote`/`rebaseline`/`disarm` as shipped, `arm` does not refuse a thread with blocked fault signals (`fault_signals_blocked()` is the caller's check), excess pool pages stay untracked and the caller scans them, and the crate creates no mapping or alias. No code change.

## 0.1.37
- CI only. New `macos-blocked-signal.yml` (manual, and on a pull request touching it) runs the blocked-signal write case five times on `macos-latest` and `macos-15-intel` with output shown. Result (run 40137219741): the write hangs in 5 of 5 rounds on both runners; README Known limits records it. Not a required check.

## 0.1.36
- Docs only. ROADMAP.md: spec-to-roadmap audit adds rows 14-25 for work named in `docs/DESIGN.md` and the README that had no row, and corrects row 5's UNVERIFIED list. Three places where DESIGN contradicts the code are recorded in row 16. No code change.

## 0.1.35
- Tests only (Linux). `tests/conformance_map_count.rs` fills the process to within 24 mappings of `vm.max_map_count` (any host limit, no root) and checks three things: a few isolated dirty pages still work (control), more isolated dirty pages than mappings left die loudly with the handler's message (a fault signal, no hang), and flushing merges the mappings back so repeated rounds stay under the limit.

## 0.1.34
- CI only. New `test-i686` job runs the suite for `i686-unknown-linux-gnu` (ubuntu-latest) and `i686-pc-windows-msvc` (windows-latest), both 32-bit processes on a 64-bit host kernel. README: 32-bit x86 is now TESTED (run 40127550486 at c5414f3); other 32-bit targets stay UNVERIFIED.

## 0.1.33
- CI only. `test-musl` is now a matrix: it also runs the suite for `aarch64-unknown-linux-musl` on `ubuntu-24.04-arm`. The `x86_64` leg keeps its check name. README: Linux aarch64 musl is now TESTED (run 40127427374 at 2cd3e1c).

## 0.1.32
- CI only. The advisory `portfolio` job is repinned from d14a22b (CodeRipper 0.9.14) to ee9c395 (0.9.24). The did-not-run exclusion for a run on the default branch was already in d14a22b; the `portfolio` job on main passed at 7a262e4 (run 40071646352). Not a required check.

## 0.1.31
- CI only. The `portfolio` caller's `uses:` line carries the trailing `# 0.9.14` comment the CodeRipper repin notice asks for. No pin change.

## 0.1.30
- CI only. `mutants.yml` now fails when the Linux run misses more than 13 mutants. Baseline: run 40064979549 at fe51c75, 170 mutants, 13 missed (1 `Inner::drop`, 6 `disarm`, 5 `flush` arithmetic, 1 `Region::drop` `>`), 126 caught, 23 timeouts, 8 unviable. Same set as the justified misses in 0.1.21. Still not a required check. The advisory `portfolio` job is also repinned from 30e012b to d14a22b (CodeRipper 0.9.14).

## 0.1.29
- CI only. New `mutants.yml` workflow (manual and weekly, not part of `ci.yml`, not a required check) runs `cargo mutants -f src/region.rs` on Linux so the cfg(unix) mutants are covered in CI. Report-only: it writes caught/missed counts and the missed list to the job summary.

## 0.1.28
- CI only. The advisory `portfolio` job is repinned from 789b012 to 30e012b. Not a required check.

## 0.1.27
- Licence only. LICENSE-MIT copyright holder is now "The dirty-ranges contributors" (was a named person), per CireSnave 2026-10-24 ("Go with your recommendations"). No code change.

## 0.1.26
- Config only. `.coderipper.toml` declares the crate's public API under `[reachability] public_api`, per symbol with a reason (`Mode`, `fault_signals_blocked`, `Scanner::scan`, `Scanner::apply_remote`, `ScanError`, and the private helpers reachable only through them: `write_through`, `rebaseline_chunk`, `blocked_fault_signals`). None of these has a caller inside the crate by design: it is a published library. Nothing removed or narrowed.

## 0.1.25
- Tests and one `let _ =` (no behaviour change). CodeRipper unused-return-values: three `flush` calls in `src/region.rs` tests assert the ranges they return; the conformance `flush` that races writers, `Region`'s `Drop` `protect` (failure already documented as ignorable) and the should-panic `run` call discard explicitly.

## 0.1.24
- No library behaviour change. Every `.rs` file starts with `// SPDX-License-Identifier: MIT OR Apache-2.0` (matches `license` in Cargo.toml); the two `allow` attributes CodeRipper flagged (`dead_code` in `tests/common/mod.rs`, `unconditional_recursion` in `tests/conformance_children.rs`) now carry a `reason`. The CodeRipper `portfolio` job is repinned from c665210 to 789b012 (the merge that stops a default-branch run failing on "ratchet not run").

## 0.1.23
- Docs only. ROADMAP.md: row 7 records the final region mutants run (command, Windows and Linux counts); rows 8-12 record the CodeRipper baseline, one per rule (reachability, unused-return-values, lint-suppression, licence) and the job's own exit.

## 0.1.22
- CI only. Adds an advisory `portfolio` job (the CodeRipper reusable workflow, pinned to c665210). Not a required check.

## 0.1.21
- Tests only (`src/region.rs` `mod tests`; no library code changed). `cargo mutants` 27.1.0 on `src/region.rs`, whole file, Windows `--lib`, at 78a083c: 170 mutants, 125 caught, 22 timeouts, 8 unviable, 15 missed. New tests: `disarm` on a region that ends at the mapping (kills `armed * page` -> `armed + page` on Windows; on Linux that mutant survives because `mprotect` past the mapping does not reliably fail), the signal-mask test now asserts its closures ran (kills `on_a_thread_that_blocks` -> `()`), and `Aliased` removes its file. The Unix-only mutants were re-run on Linux (rust:bookworm): `fault_signals_blocked` x3 and, after the new tests, `on_a_thread_that_blocks` and `Aliased::drop` are caught. 9 remain, each with no observable effect: `Inner::drop` -> `()` (leaks the pool; only a leak checker sees it); `Region::disarm` -> `Ok(())` and `armed > 0` -> `<` (the `Drop` that follows unprotects anyway; only the error return differs, and forcing `mprotect` to fail needs an unmapped range, racy across test threads); `Region::flush` loop condition `j + 1 < len && dirty[j + 1] == dirty[j] + 1` (3 mutants: protect page by page instead of by run, same end state); `i = j + 1` inside `cfg(dirty_ranges_conformance)` (2 mutants, exercised by the conformance controls job); `Region::drop` `armed > 0` -> `>= 0` (a zero-length protect whose failure is ignored).

## 0.1.20
- Docs only. ROADMAP.md marks rows 1-6 done and row 7 partly done (region mutation re-run and the publish remain), records the UNVERIFIED platforms and the published state (0.1.0-0.1.2 on crates.io), and `Cargo.toml` `description` no longer says "name reserved; first release pending".

## 0.1.19
- Docs only. README NetBSD row states the evidence: 5 consecutive green BSD runs on `main` (39651281175, 39808283210, 39821155713, 39822655046, 39824176019); the pkgin install is flaky, 2 of the 5 used the rustup fallback.

## 0.1.18
- CI only. The BSD workflow gains `workflow_dispatch`, so a run on `main` can be started without a push (used to count consecutive NetBSD runs). Triggers otherwise unchanged.

## 0.1.17
- CI only. NetBSD `Install Rust` tries `pkgin install rust` twice (240 s each), then falls back to rustup's NetBSD build from static.rust-lang.org; `Install Rust` now has 25 minutes. The pkgin mirror stalled it again in run 39394658935 (and on its re-run), so no NetBSD test ran. The Tests steps are unchanged.

## 0.1.16
- CI only. NetBSD `Install Rust` retries `pkgin install rust` up to 3 times, each attempt bounded by `timeout 300`, because the pkgin mirror stalled the step to its 20-minute limit in runs 39370039359 and 39381650352 (no test ran in either).

## 0.1.15
- Repo metadata only. Adds `.github/CODEOWNERS` (`* @ciresnave`).

## 0.1.14
- README only. TESTED rows from CI run 39381650147 (PR #19 at `5ba2758`, all 17 jobs success): Linux aarch64 glibc, Linux x86_64 musl, Windows arm64, macOS x86_64. The three BSD rows now cite the green run on `main` (39381482015 at `f326856`) instead of the PR run. Linux aarch64 musl stays UNVERIFIED.

## 0.1.13
- CI only. `test` also runs on `ubuntu-24.04-arm` (Linux aarch64 glibc), `windows-11-arm` and `macos-15-intel` (macOS x86_64); new job `test (linux x86_64 musl)`. README rows move to TESTED only from a green run.

## 0.1.12
- README: FreeBSD 15.1, OpenBSD 7.9 and NetBSD 11.0 (x86-64, QEMU VMs) are TESTED, from `bsd.yml` run 39379433479 on PR #18 at `358ecf8`: 95 lib tests, the conformance suite, and the suite again with the controls compiled in, on all three; the blocked-signal write dies with signal 11 on all three.

## 0.1.11
- Tests only. NetBSD cause found (run 39378372000): `mprotect` cannot raise a mapping that was created `PROT_NONE` (`Permission denied`), so the signal-chaining cases' own handler could never open its page and the store re-faulted forever. With the page mapped read/write first, both chaining cases pass on NetBSD. `mprotect_can_raise_a_mapping_created_prot_none` now records the OS's answer and lets only NetBSD refuse. Not a crate defect: `Region` only toggles protection on a mapping the caller made readable and writable.

## 0.1.10
- `bsd.yml`: per-step timeouts (20 minutes for installing Rust, 30 for each test step), because the NetBSD job sat in `Install Rust` for 30+ minutes on two attempts of run 39370039359 while FreeBSD and OpenBSD finished.

## 0.1.9
- Tests only. NetBSD hung in both signal-chaining cases at the store to the other handler's own page (run 39367038289, step markers): that page was mapped `PROT_NONE`, and the suspect is NetBSD refusing to raise protection on such a mapping. The page is now mapped read/write and then made inaccessible; the other handler reports a failed `mprotect`; a new test `mprotect_can_raise_a_mapping_created_prot_none` asks the OS directly. README: FreeBSD 15.1 and OpenBSD 7.9 rows TESTED from the BSD workflow, NetBSD stays UNVERIFIED (hang).

## 0.1.8
- Tests only: the signal-chaining conformance child prints a `STEP` marker at each stage, so a hung child's output says where it stopped. First BSD VM run (PR #18, run 39366345598): FreeBSD 15.1 and OpenBSD 7.9 pass everything (95 lib tests, conformance with and without controls); NetBSD 11.0 passes the lib tests and the other conformance cases but `chaining_with_the_other_handler_installed_before_ours` and `..._after_ours` hang. Cause not yet known.

## 0.1.7
- New workflow `bsd.yml`: FreeBSD 15.1, OpenBSD 7.9 and NetBSD 11.0 (x86-64) in QEMU VMs through `cross-platform-actions/action` v1.6.0 (pinned by SHA), each running the tests and the conformance suite with the controls compiled in. Not yet run: the README rows stay UNVERIFIED until it is green. README Known limits gain the observation from macOS hang-hunt run 39358930277 that the blocked-signal write likely livelocks on the faulting store.

## 0.1.6
- New CI job `miri (safe modules)`: `diff`, `range`, `scan` and `page_state` tests under Miri with strict provenance, on a pinned nightly (`nightly-2026-09-29`). The unsafe paths cannot run under Miri; `docs/DESIGN.md` now names each as UNVERIFIED-by-Miri with the real-mapping tests that cover it.

## 0.1.5
- Tests and CI only. A conformance child that hangs now has its stacks captured before it is killed (macOS `sample`), so the failure message says where it is stuck. New manual workflow `macOS hang hunt` (`workflow_dispatch`) runs the whole conformance suite repeatedly on a macOS runner and stops at the first failure. Context: `conformance controls (macos-latest)` hung once in `flush_without_reprotect_loses_updates_control` (run 39287647738, `main` at `cf67413`) and passed 5 of 5 re-runs of the same job.

## 0.1.4
- README: status, API list and platform table brought up to date. TESTED rows come only from our own CI (run 39287647738, `main` at `cf67413`): Linux x86_64 glibc, Windows x86_64, macOS arm64 (except the blocked-signal write). Everything else is UNVERIFIED. Records one macOS failure of a conformance control in that run.

## 0.1.3
- Tests only. `cargo mutants` 27.1.0 on `src/region.rs`, no exclusions, Windows `--lib`, at 51af928: 168 mutants, 106 caught, 22 timeouts (non-terminating), 7 unviable, 33 missed. 18 were test gaps and are now killed by new tests (error text and `source`, `set_mode` page selection and offsets, `rebaseline` byte range, `apply_remote` page boundary, non-adjacent pages re-armed, drop/disarm unprotect every page); 3 are in `fault_signals_blocked`, which is Unix-only and was re-run on Linux (3 of 3 caught). The other 12 are not killed (re-run of the touched functions after the new tests, `apply_remote` re-run alone; the whole file was not re-run):
  - `Inner::drop` -> `()`: leaks the baseline pool; no test can see a leak.
  - `Region::disarm` (`Ok(())`, `armed > 0` with `<`, `armed * page` with `+`): `disarm` consumes `self`, so `Drop` unprotects the pages anyway; only a failing `VirtualProtect`/`mprotect` would show it, and that needs fault injection.
  - `Drop for Region` `armed > 0` -> `>=`: an unprotect of length 0, whose failure is ignored.
  - `flush` run grouping (`<` -> `>`, `+` -> `*` in the adjacency test): no grouping means one `protect` per page; same result, more calls.
  - `flush` `i = j + 1` (two mutants): inside `#[cfg(dirty_ranges_conformance)]`, so not compiled here; the conformance controls job exercises it.
  - Test-module helpers `on_a_thread_that_blocks` and `Aliased::drop`.

## 0.1.2
- New `Region::rebaseline(offset, len)`: set the baseline of a range from the bytes that are in the region now, writing nothing to the region. For a write someone else already made (for example another process on the shared file) that must not be reported as local. `apply_remote` writes through the alias and can overwrite a newer foreign write; `rebaseline` cannot.

## 0.1.1
- New `Mode { Trapped, Scanned }` and `Region::set_mode(range, mode)`: switch page-aligned parts of a region between trapped (read-only, first write faults) and scanned (writable, compared with the baseline at each flush) at runtime. Every page starts trapped. Writes made before a switch are still reported by the next flush. `PageState::abort_flush`.

## 0.1.0
- Breaking: `Region::arm` takes a fourth argument, `alias: Option<*mut u8>` (a second writable mapping of the region). New `Region::apply_remote(offset, &[u8])` writes through the alias and updates the baseline so the write is not reported (`Error::NoAlias` without an alias, `Error::OutOfRegion` outside the region, nothing written on error). New `Region::disarm(self)` unprotects explicitly and reports failure. Tested on Windows; Unix by CI only.

## 0.0.9
- `SECURITY.md`: private reporting via GitHub, RustSec filing for soundness bugs, credit policy.

## 0.0.8
- Windows page-fault trapping: `Region` now works on Windows (`VirtualProtect` plus a vectored exception handler that saves and restores the last error and chains unrelated exceptions). The conformance suite runs on Windows too (including its controls, the VEH chaining cases and the stack-overflow cases); the Unix-only cases (libc `FILE` lock, blocked-signal write, signal-mask probe) stay Unix-only. New CI check `conformance controls (windows-latest)`.

## 0.0.7
- Known limit: on the GitHub `macos-26-arm64` runner image a write from a thread that blocks `SIGSEGV`/`SIGBUS` to a trapped region hangs instead of being killed (run 39182659564). The test accepts a hang on macOS only and prints the outcome; macOS stays NOT TESTED for that case.
- Rest of the conformance suite: `tests/conformance_children.rs` (blocked-signal write is fatal, chaining with another handler installed before and after ours, stack overflow with the trap armed behaves as without it, failed `protect` in the handler kills the process) and `tests/conformance_alloc.rs` (allocator that faults in its own critical section, with a control showing an allocating handler deadlocks). Child-process cases run through `tests/common`.

## 0.0.6
- Conformance suite (`tests/conformance.rs`), ported from the SDK lane's spike: page size and boundary-straddling ranges, pool exhaustion with scan fallback, stores racing the flush window, faults inside a libc `FILE` lock, `errno` preserved. Controls (compiled only with `--cfg dirty_ranges_conformance`) show the checks can fail: clobbered `errno`, and a flush that skips re-protecting. New CI job `conformance`.
- `fault_signals_blocked()` (Unix): whether the calling thread blocks `SIGSEGV`/`SIGBUS`. A thread that blocks them must not write to a trapped region (the process is killed: fatal, never silent corruption); `Region::arm` does not check the arming thread (PM ruling 2026-10-18: the writers are what matter).

## 0.0.5
- Unix page-fault trapping: `Region::arm` / `flush` / `armed_pages` / `page_size`, a process-wide `SIGSEGV`/`SIGBUS` handler with a lock-free multi-region registry (64 slots), `mprotect`, and double-buffered baselines. `PageState::abort_capture`. Linux glibc tested locally (Docker); macOS, FreeBSD, NetBSD only type-checked. Not yet: Windows, mode switching, `apply_remote`, the conformance cases in CI.

## 0.0.4
- `Scanner`: scan mode over byte slices (baseline, coalesced changed ranges, `apply_remote` without echo). Safe code, no OS dependency. Mutation-tested (cargo-mutants 27.1.0, no exclusions): 55 mutants over range/diff/scan, all caught or non-terminating.

## 0.0.3
- Docs: README platform table (TESTED/UNVERIFIED) and the trap-conformance results and handler rules in `docs/DESIGN.md`.

## 0.0.2
- Safe core, no OS code yet: `Range`, `coalesce`, `diff` (byte-exact, block-skipping), and the atomic `PageState` machine with Loom tests (`RUSTFLAGS="--cfg loom" cargo test --release loom_`). New CI job `loom`.

## 0.0.1
- Add draft design (`docs/DESIGN.md`) and `ROADMAP.md`. 0.1.0 is the first real release.
- Plan: first-class support for Windows, Linux, macOS, FreeBSD, NetBSD, OpenBSD.
- Add CI (fmt, clippy, test on Linux/Windows/macOS, doc, MSRV 1.94, cargo-deny), `deny.toml`, edition 2024, `rust-version = "1.94"`, and an empty lib skeleton.

## 0.0.0
- Reserve the crate name.
