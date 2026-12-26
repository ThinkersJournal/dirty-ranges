# dirty-ranges

Detect which byte ranges of a memory region changed.

**Status: pre-release (0.1.x), partial** (partial = some platform cells below are UNVERIFIED or NOT TESTED, and ROADMAP rows 27 and 28 are open). The API may still change (a breaking change bumps the second number
while we are below 1.0). Page-fault trapping works on Unix and Windows; `Scanner` (scan mode over byte slices)
is safe code with no OS dependency. The design is in [`docs/DESIGN.md`](docs/DESIGN.md).

## What exists

- `Region::arm(ptr, len, pool_pages, alias)`: keep pages read-only; the first write to each faults into a
  handler that copies a baseline and unprotects the page. `alias` is an optional second, writable mapping of
  the same bytes.
- `Region::flush()`: the byte ranges written since the last flush (sorted, coalesced, byte-exact; a store of
  the value already there reports nothing).
- `Region::set_mode(range, Mode::{Trapped, Scanned})`: per page-aligned range, switch between trapping and
  comparing against the baseline at each flush.
- `Region::apply_remote(offset, bytes)`: write someone else's bytes through the alias and into the baseline so
  they are not reported. `Region::rebaseline(offset, len)`: take bytes already in the region as the baseline,
  writing nothing.
- `Region::disarm`, `armed_pages`, `page_size`; `fault_signals_blocked()` (Unix); `Scanner`, `diff`, `coalesce`. Crate-level files: [`ROADMAP.md`](ROADMAP.md) (the numbered rows cited below), [`CHANGELOG.md`](CHANGELOG.md). Minimum Rust 1.94, edition 2024; dependencies are `libc` on Unix and `windows-sys` on Windows (`Cargo.toml`).
- Byte-exact and no-change claims are tested: `diff` by `equal_slices_report_nothing`, `range_starts_at_first_and_ends_at_last_differing_byte` and a property test `agrees_with_the_byte_at_a_time_reference` (`src/diff.rs`); `Scanner` by `writing_the_same_value_reports_nothing` (`src/scan.rs`). "`Scanner` has no OS dependency" is checked by `tests/scanner_has_no_os_dependency.rs`, which reads `scan.rs`, `diff.rs` and `range.rs` for OS tokens.

## Using `Region` (read from the source, `src/region.rs`)

- `Region::arm(ptr: *mut u8, len: usize, pool_pages: usize, alias: Option<*mut u8>) -> Result<Region, Error>` is `unsafe`. `ptr..ptr+len` must be a live mapping that stays valid until the `Region` is dropped; `ptr` and `len` must be whole OS pages, otherwise it returns `Error::Misaligned` (test `a_misaligned_pointer_is_refused`). Nothing may `read()`/`recv()` from the OS into it while armed. The memory is whatever mapping you give it (the conformance tests use a file mapping); other kinds are untested here.
- `pool_pages` is the number of page-sized buffers you give the region for baselines: it tracks `min(len / page, pool_pages / 2)` pages (integer division: an odd `pool_pages` rounds down; the pages tracked are the first ones) (two buffers per page: each page has two baseline buffers and a per-page flag says which holds the baseline; `flush` copies the live page into the buffer that is not the baseline, diffs the two, and flips the flag, so the snapshot becomes the next baseline with no second copy: `src/region.rs:525-545`, `:705-727`). Pages beyond that stay writable and untracked and you scan them yourself; `armed_pages()` says how many are tracked (test `a_small_pool_arms_only_what_it_can_hold_and_leaves_the_rest_writable`).
- `alias` is a second, writable mapping of the same bytes at another address, supplied by you (map the same pages a second time; the unit tests do this); only `apply_remote` needs it, and without one it returns `Error::NoAlias`.
- `flush()` returns `Vec<Range>` (`Range { offset, len }`); `flush_into(&mut Vec<Range>)` appends instead. `Error` has five variants (`src/region.rs:14-30`): `Misaligned` (not whole pages), `RegistryFull` (64 regions already), `NoAlias` (`apply_remote` without an alias), `OutOfRegion` (`offset..offset+len` outside the region), `Os` (an OS call failed, carrying the `io::Error`). `Error` and `ScanError` implement `Display` and `std::error::Error` (`region.rs:32,59`; `scan.rs:17,40`). Offsets in the returned `Range`s are from the start of `ptr`.
- Scan mode without a `Region`: `let mut sc = Scanner::new(&live);` copies `live` into the scanner as its baseline (it keeps its own copy, `src/scan.rs:42`); after the bytes change, `sc.scan(&live)? -> Vec<Range>` returns the changed ranges (sorted, coalesced) and makes `live` the new baseline; `ScanError` if `live` is a different length (`src/scan.rs:52-69`). `sc.apply_remote(offset, bytes)` marks someone else's write so it is not reported. `diff(old, new, base, &mut out)` (`base` is added to each range's offset, `src/diff.rs:4-5`) appends the byte-exact differing runs of two equal-length slices (it panics on different lengths, `src/diff.rs:13`), and `coalesce(&mut ranges)` sorts and merges overlapping or touching ranges and drops empty ones (`src/range.rs:17`).
- Pool sizing: give `pool_pages >= 2 * (len / page)` to track the whole region; with less, only the first `pool_pages / 2` pages are tracked and the rest you scan yourself (`docs/DESIGN.md` line 83).
- `Region` is `Send` and `Sync`; `flush` takes `&mut self`, so there is one flusher at a time while other threads write (test `stores_racing_the_flush_window_are_never_lost`). The `unsafe impl Send/Sync` (`:309-310`) is a promise in the source, not checked by a test of its own; ThreadSanitizer is not run (see below).
- Windows uses a vectored exception handler (`src/sys/windows.rs`), not signals; `fault_signals_blocked()` exists only on Unix, and no Windows analogue of a blocked fault signal was tested.
- Overhead: `docs/DESIGN.md` "Performance targets" lists targets and earlier spike figures, not results of this crate. `benches/perf.rs` measures them (`cargo bench --bench perf`); no CI workflow runs it, so no result of ours is cited.
- crates.io: `dirty-ranges` 0.1.41 is the newest published version (crates.io API read 2026-12-26; control: the same call returned `serde` 1.0.230). This README describes the repository head (0.1.65 at `dc332f9`), not 0.1.41.

## Platform support

A platform is **TESTED** only when this crate itself passes the trap-conformance cases in our CI on it.
"Harness" is the earlier throwaway spike (not this crate; run 39144443214, 2026-10-18); its column says what that spike measured, and its macOS arm64 cell says the spike's one Linux-shaped assertion failed because macOS killed the child with SIGKILL where Linux gives SIGSEGV. "Trap-conformance cases" are the tests in `tests/conformance.rs` (page-size and page-straddling ranges, `flush_into`, pool exhaustion, stores racing the flush window, faults inside a libc file lock, threads spawned while others fault, errno preserved across a fault) plus `conformance_alloc`, `conformance_children`, `conformance_map_count`, `conformance_registry` and `conformance_tmpfs`. "Conformance controls" are cases that need a deliberately broken crate to prove they can fail; they run only with `RUSTFLAGS="--cfg dirty_ranges_conformance"` (`tests/conformance.rs:3`) and have their own CI job. A "typed skip" is a case that prints "case NOT RUN on this host" and passes without testing, and the harness reads that line as a skip, not as a pass.
"This crate" is our own CI: run 39287647738 on `main` at `cf67413` (2026-10-19), jobs `test` and
`conformance controls` on GitHub-hosted `ubuntu-latest`, `windows-latest` and `macos-latest`.

**Re-read at `main` `dc332f9` (2026-12-26), from each run's jobs list:** `ci.yml` run 51471498301, attempt 2: 23 jobs, 23 success (`test` on `ubuntu-latest`, `ubuntu-24.04-arm`, `windows-latest`, `windows-11-arm`, `macos-latest`, `macos-15-intel`, x86_64 and aarch64 musl, both i686 targets, and `conformance controls` on `ubuntu-latest`, `windows-latest` and `macos-latest`; attempt 1 had 22 success and 1 cancelled, `conformance controls (macos-latest)`, which passed on the rerun, one sample). `bsd.yml` run 51471497664: FreeBSD, OpenBSD and NetBSD 3 of 3 success. `qemu-64k.yml` run 51899938286: 7 test executables, 118 tests, 0 failed (the 64 KiB row below lists 5 executables and 113 tests, read at PR #45, job 121086781674; the `dc332f9` run, job 160460836739, has 7 and 118: `conformance_registry` and `conformance_tmpfs` were added after #45, and `conformance` and `lib` gained tests), kernel `7.0.0-56-generic-64k` (the workflow installs the newest 64k kernel package when it runs, `tools/qemu-64k/fetch-kernel.sh:10`; the row below ran `7.0.0-38`), `getconf PAGESIZE = 65536`. `sanitizers.yml` run 51772060838: AddressSanitizer success. The runs named in the rows below are the earlier runs that first showed each row; a row's TESTED label stands on the current read above, not on the older run alone. There is no `conformance controls` job for `macos-15-intel`.

| Platform | Harness result | This crate |
|---|---|---|
| Linux x86_64, glibc | PASS | **TESTED** (CI) |
| Linux aarch64, glibc | PASS | **TESTED** (CI, `ubuntu-24.04-arm`; run 39381650147 on PR #19 at `5ba2758`) |
| Linux x86_64, musl | PASS | **TESTED** (CI, `x86_64-unknown-linux-musl` on `ubuntu-latest`; same run) |
| Linux aarch64, musl | PASS | **TESTED** (CI, `aarch64-unknown-linux-musl` on `ubuntu-24.04-arm`, binary linked against musl, run on the glibc host; run 40127427374 on PR #39 at `2cd3e1c`, 97 lib tests passed) |
| Windows x86_64 | PASS | **TESTED** (CI) |
| Windows arm64 | PASS | **TESTED** (CI, `windows-11-arm`; same run) |
| macOS arm64 (16 KiB pages) | PASS, except one Linux-shaped assertion (macOS kills with SIGKILL; still fatal) | **TESTED** (CI), except the blocked-signal write below (NOT TESTED) |
| macOS x86_64 | PASS | **TESTED** (CI, `macos-15-intel`; same run) |
| FreeBSD 15.1 | PASS (VM) | **TESTED** (CI, `bsd.yml`, QEMU VM, rustc 1.98.1; run 39381482015 on `main` at `f326856`) |
| OpenBSD 7.9 | UNVERIFIED | **TESTED** (CI, `bsd.yml`, QEMU VM, rustc 1.94.1; same run) |
| NetBSD 11.0 | UNVERIFIED | **TESTED** (CI, `bsd.yml`, QEMU VM; 5 consecutive green runs on `main`, 39651281175 to 39824176019; rustc 1.96.1 from pkgin or 1.99.1 from the rustup fallback, because the pkgin install is flaky: 2 of the 5 fell back; not re-read at `dc332f9`). NetBSD refuses `mprotect` on a mapping created `PROT_NONE`; a test fixture had relied on it |
| Linux with 64 KiB pages (aarch64) | UNVERIFIED | **TESTED under emulation (functional only, not hardware)** (CI, `qemu-64k.yml`: Ubuntu `7.0.0-38-generic-64k` kernel booted under `qemu-system-aarch64` 8.2.2 TCG, `-cpu neoverse-n1`, on `ubuntu-24.04-arm`; the log shows `getconf PAGESIZE = 65536` and `KernelPageSize: 64 kB`; the suite (`aarch64-unknown-linux-musl` binaries: conformance 6, alloc 1, children 6, map_count 3, lib 97) passed, run 40165909272 on PR #45 at `9608c7a`). Timing, TLB and hardware behaviour are not covered. `-cpu max` hung the guest kernel before init and `cortex-a72` stalled the first conformance test; neither was investigated |
| 32-bit x86 (`i686-unknown-linux-gnu`, `i686-pc-windows-msvc`) | UNVERIFIED | **`i686-pc-windows-msvc`: TESTED** (CI, `windows-latest`; run 40127550486 on PR #40 at `c5414f3`, 95 lib tests passed). **`i686-unknown-linux-gnu`: TESTED** (CI, `test (i686-unknown-linux-gnu)`, `ubuntu-latest` = `ubuntu-26.04`; green on `main` run 50019605717 at `6851ab9`, lib 98 passed, conformance, alloc, children suites pass). One case does not run there: the three `tests/conformance_map_count.rs` cases need one page mapping per free slot of a 1,048,576 `vm.max_map_count` (4 GiB, more than a 32-bit process has; `mmap` fails with ENOMEM), so on 32-bit they print "case NOT RUN on this host" and pass without testing (typed skip, 0.1.50, #57). It was red 2026-11-16 to 2026-11-19 before that skip. ROADMAP row 26 |
| Other 32-bit targets (32-bit ARM, 32-bit on a 32-bit kernel) | UNVERIFIED | UNVERIFIED |

`vm.max_map_count` exhaustion: **TESTED on Linux** (64-bit processes only: on a 32-bit process a large limit cannot be filled, the cases print "case NOT RUN on this host" and pass without testing, as on the `ubuntu-26.04` image, limit 1,048,576) (CI, `tests/conformance_map_count.rs`, run 40132071381 on PR #41 at `58ea54d`, green on `ubuntu-latest`, `ubuntu-24.04-arm` and x86_64 musl; the process is filled to 24 mappings short of the limit, which was 262144 on `ubuntu-latest` in the log of the earlier run 40127977219; the later runs hide a passing test's output, so the fill on the arm and musl legs was not seen). Isolated dirty pages beyond what is left kill the process with the handler's message (`dirty-ranges: mprotect failed in the fault handler, aborting`, written by `src/sys/unix.rs`), and `flush` merges the mappings back (`flushing_merges_the_mappings_back`). Not run on other systems (macOS and the BSDs have no such limit file).

Mapped file on tmpfs (Linux): **TESTED** (CI `test-tmpfs`: the whole suite with `TMPDIR=/dev/shm`, and `tests/conformance_tmpfs.rs` asserts by `statfs` that the temp directory is tmpfs; run 40169611110 on PR #47 at `b930b4c`). Not tested: WSL2 `/mnt/c`, network or FUSE file systems, antivirus on Windows.

Also UNVERIFIED: coexistence with real JVM or Go signal handlers. AddressSanitizer on Linux x86-64 is TESTED (`sanitizers.yml` run 51772060838, 1 job, success: the suite passes with ASan's handler at the end of the chain); ThreadSanitizer is NOT run in CI (no job): `sanitizers.yml` says it would report the handler's page copy as a data race and that the reports are inherent to the design, but no run of ours is cited for that, so it is UNVERIFIED here.
Miri runs in CI on the safe modules (`diff`, `range`, `scan`, `page_state`; job `miri (safe modules)`, success in `ci.yml` run 51471498301); the unsafe paths cannot run under it
and are listed as UNVERIFIED-by-Miri in `docs/DESIGN.md`. The BSD jobs (`bsd.yml`) were green for FreeBSD, OpenBSD and NetBSD in run 39381482015 and again at `dc332f9` (run 51471497664; VMs, x86-64 only; run on `main`).

macOS CI note: in run 39287647738 (`main` at `cf67413`), attempt 1, the `conformance controls (macos-latest)` job (job 118179352523) failed once (attempts 2 to 6 passed, so the run now reads success), in the control
`flush_without_reprotect_loses_updates_control` (a test that deliberately breaks the crate; the child process
hung). The same job passed on the runs before it (`51af928`, `11665fc`). It has recurred since, and a similar hang of a control child is recorded on `macos-15-intel`, seen in the manual `macos-hang-hunt.yml` runs and not in `ci.yml` (`controls::errno_restore_control`): ROADMAP rows 14 and 28 and issue #55. The cause is UNKNOWN and #55 is open.

## Known limits

- **A thread that blocks `SIGSEGV`/`SIGBUS` must not write to a trapped region.** The kernel cannot deliver the fault to our handler, so on Linux it kills the process with `SIGSEGV`. That is fatal and loud, never silent corruption, and it is tested on Linux (`a_write_from_a_thread_that_blocks_the_fault_signals_is_fatal`, `tests/conformance_children.rs`). The earlier spike saw a `SIGKILL` on macOS; this crate's CI does not, see the macOS text below. **macOS: on the GitHub `macos-26-arm64` runner image (run 39182659564) the write HANGS instead; the spike saw a kill on other hardware. Documented limit, not fixed; macOS is NOT TESTED for this case. Measured again 2026-10-24 (run 40137219741, `macos-blocked-signal.yml`): the write HANGS in 5 of 5 rounds on `macos-latest` (arm64) and in 5 of 5 on `macos-15-intel` (x86_64), until the test's 90 s limit kills the child. So it is a hang on both macOS architectures of the hosted runners, not a one-off.** `fault_signals_blocked() -> bool` is true when the calling thread blocks `SIGSEGV` or `SIGBUS` (`pthread_sigmask`, `src/region.rs:286`, `src/sys/unix.rs:29`), so a caller can check a thread before it writes. `Region::arm` does not check the arming thread: the writers are what matter.
  *Likely mechanism (not proven):* in the macOS hang-hunt run 39358930277 the `sample` stacks of the hung child show the writing thread on a Rust frame in the test binary, not waiting in a system call, while the other threads wait: it looks like the faulting store being re-executed forever (a livelock) rather than the process being killed. The frame is unsymbolised.
- Never `read()`/`recv()` from the OS into a trapped region: the kernel reports `EFAULT` or a partial write instead of faulting. No test for this on `main` yet.
- At most 64 regions per process: the 65th `Region::arm` returns `Error::RegistryFull`, and a dropped region frees its
  slot. **TESTED** (`tests/conformance_registry.rs`, own process; the 65th arm was accepted when the limit was
  mutated to 65: a by-hand mutation, no CI run id kept, recorded in CHANGELOG 0.1.48).

Licensed under MIT OR Apache-2.0.
