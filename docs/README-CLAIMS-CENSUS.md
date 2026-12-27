# README claims census (draft, README at origin/main dc332f9, read 2026-12-26; census only, nothing built)
Backing = a test name, a CI job, or a named reason. "GAP" = no test or named reason found by me.

| # | README claim (line) | Backing | Status |
|---|---|---|---|
| 1 | Trapping works on Unix and Windows (6) | platform table rows, CI jobs test + conformance controls | per-row; see 20-24 |
| 2 | Scanner is safe code, no OS dependency (6) | crate `#![deny(unsafe_code)]` (lib.rs:6), scan.rs has no cfg/unsafe; safe-code half = compiler lint; "no OS dependency" half: no test, only the absence of cfg in scan.rs | half named reason, half GAP |
| 3 | arm: first write faults, handler copies baseline, unprotects page (11) | one_written_byte_is_reported_once, a_write_after_a_flush_is_trapped_again; "copies a baseline" only via rebaseline/remote-write tests | partly indirect |
| 4 | alias = optional second writable mapping of same bytes (12) | a_remote_write_lands_in_the_region_and_is_not_reported, a_remote_write_needs_an_alias | tested |
| 5 | flush: sorted, coalesced, byte-exact (14) | writes_in_different_pages_give_separate_ranges, a_run_crossing_a_page_boundary_is_one_range, flush_into_appends_and_matches_flush (sorted order of existing contents) | tested |
| 6 | a store of the value already there reports nothing (15) | storing_the_value_already_there_reports_nothing, a_scanned_page_ignores_a_store_of_the_value_already_there | tested |
| 7 | set_mode per page-aligned range, Trapped/Scanned (16) | set_mode_switches_the_pages_asked_for_and_only_those, set_mode_refuses_a_range_that_is_not_whole_pages, scanned_and_trapped_pages_side_by_side_coalesce_across_the_boundaries | tested |
| 8 | apply_remote not reported (18) | a_remote_write_* (several tests) incl. a_remote_write_to_a_dirty_page_leaves_the_local_write_reported | tested |
| 9 | rebaseline takes bytes as baseline, writes nothing (19) | a_foreign_write_is_rebaselined_without_being_reported_or_touched, rebaseline_never_overwrites_a_concurrent_foreign_write (mutation-checked, ROADMAP row 7) | tested |
| 10 | disarm, armed_pages, page_size (21) | disarm_makes_the_pages_writable, the_page_size_is_the_runtime_one; armed_pages: asserted inside several tests, no test named for it | armed_pages GAP (indirect only) |
| 11 | fault_signals_blocked() (Unix) (21) | the_query_reports_whether_this_thread_blocks_the_fault_signals | tested |
| 12 | Platform: TESTED only when this crate passes conformance in our CI (25) | definition; each row cites a run | rows below |
| 13 | Linux x86_64/aarch64 glibc/musl, Windows x86_64/arm64 TESTED (32-37) | cited runs 39287647738@cf67413, 39381650147, 40127427374 | refs old (Oct 2026); not re-read at current main by me | UPDATE 2026-12-26 (jobs list of ci.yml run 51471498301 at main dc332f9, attempt 2, 23 of 23 success): `test (ubuntu-latest)`, `test (ubuntu-24.04-arm)`, `test (linux x86_64 musl)`, `test (linux aarch64 musl)`, `test (windows-latest)`, `test (windows-11-arm)`, `conformance controls (ubuntu-latest)`, `conformance controls (windows-latest)` all success. The README still cites the older runs; the current ones are a read, not a README edit.
| 14 | macOS arm64 and x86_64 TESTED except blocked-signal write (38-39) | run 39287647738@cf67413 | old ref; hunts since show the macos-15-intel job refusing at arm on the row-29 branch (not on main). Current main's macOS intel job state NOT read by me: GAP until read | UPDATE 2026-12-26: `test (macos-15-intel)` and `test (macos-latest)` green at dc332f9 (run 51471498301); `conformance controls (macos-latest)` completed green on rerun attempt 2 (job 160460850235, 05:09:21Z-05:11:47Z). The macOS rows now have a completed result at main for every job of that run. Still not covered: row 27 (blocked-signal write NOT TESTED) and row 28 (intel arming refusals on the row-29 branch, cause UNKNOWN).
| 15 | FreeBSD/OpenBSD/NetBSD TESTED (40-42) | bsd.yml runs cited | old refs, not re-read | UPDATE 2026-12-26: `bsd.yml` run 51471497664 at dc332f9: `test (freebsd 15.1 VM)`, `test (openbsd 7.9 VM)`, `test (netbsd 11.0 VM)` 3 of 3 success. README says "5 consecutive green runs" for NetBSD at older runs; one run at dc332f9 does not re-establish five.
| 16 | 64 KiB pages under emulation, functional only (43) | qemu-64k.yml run cited | old ref | UPDATE 2026-12-26: re-run at main dc332f9 by dispatch, run 51899938286, job 160460836739 success (04:59:19Z-05:01:19Z): kernel `Linux 7.0.0-56-generic-64k aarch64`, `getconf PAGESIZE = 65536`, `QEMU64K-RESULT failed=0` (the job asserts those lines). I did not count the test executables run.
| 17 | i686 TESTED (44) | cited runs | old refs | UPDATE 2026-12-26: `test (i686-unknown-linux-gnu)` and `test (i686-pc-windows-msvc)` success in ci.yml run 51471498301 at dc332f9.
| 18 | Other 32-bit UNVERIFIED (45) | none (a negative) | fine, states absence |
| 19 | max_map_count TESTED Linux 64-bit (47) | conformance_map_count tests: a_few_dirty_pages_fit_under_the_map_limit, exhausting_the_map_count_aborts_loudly, flushing_merges_the_mappings_back | tested |
| 20 | tmpfs TESTED; WSL2 /mnt/c not tested (49) | conformance_tmpfs; the efault branch measured WSL2 /mnt/c once (unmerged) | tested / named |
| 21 | ASan TESTED, TSan reports page copy as race (51) | sanitizers.yml | CI job named; census must read the job's last run | UPDATE 2026-12-26: ASan: `sanitizers.yml` run 51772060838 at dc332f9, job `AddressSanitizer (Linux x86-64)` success. TSan: README sentence reworded (commit 40a3844) to "not run in CI, UNVERIFIED". JVM/Go coexistence stays UNVERIFIED (no job, no test; a stand-in handler is what the chain tests use).
| 22 | Miri on safe modules (52) | CI job; "unsafe paths listed UNVERIFIED-by-Miri in DESIGN.md" | check DESIGN.md list exists |
| 23 | macOS CI note: one failure, not yet investigated (55-57) | historic note on run 39287647738 | stale: reads as current; GAP (should point at row 27/28) |
| 24 | Blocked thread write is fatal and loud on Linux (61) | a_write_from_a_thread_that_blocks_the_fault_signals_is_fatal (Linux) | tested Linux; macOS stated NOT TESTED, hang measured 5/5 per arch (run 40137219741) |
| 25 | "Likely mechanism (not proven)" livelock (62) | hunt run 39358930277 sample stacks | labelled hypothesis; fine |
| 26 | Never read()/recv() into trapped region: EFAULT/partial (63) | no test on main; the pipe-read test is on unmerged branch test/readme-efault (Linux green in WSL) | GAP on main, branch exists |
| 27 | At most 64 regions, 65th returns RegistryFull, freed slot reusable (64-66) | the_sixty_fifth_region_is_refused_and_a_freed_slot_is_reusable; mutation checked | tested |

Gaps to ticket (known-bad each): #2 no-OS half, #10 armed_pages, #14 current-main macOS read, #23 stale note, #26 merge efault test, rows 13/15-17/21 re-read at current main.

## Re-read at main dc332f9 (gaps c and f), read 2026-12-26T02:57Z

- `ci.yml` run 51471498301 (push, 2026-12-24T00:17Z), counted from the run's jobs list: 23 jobs = 22 success + 1 cancelled (`conformance controls (macos-latest)`, no failing step; runner class, not a result). The RUN's conclusion is `failure` (a cancelled job, no failed job). Green in it: `test` on macos-15-intel, macos-latest, ubuntu-latest, ubuntu-24.04-arm, windows-latest, windows-11-arm, i686 linux, i686 windows, linux x86_64 musl, linux aarch64 musl, tmpfs; miri; conformance controls on ubuntu and windows. There is no `conformance controls` job for macos-15-intel in that run. An earlier version of this line said 26 jobs / 25 success: wrong, it counted the 3 jobs of the bsd.yml run as well.
- `bsd.yml` run 51471497664 on dc332f9: 3 jobs = 3 success (openbsd 7.9, freebsd 15.1, netbsd 11.0 VMs); run conclusion success. `sanitizers.yml` run 51772060838 (schedule, 2026-12-25) on dc332f9: 1 job (`AddressSanitizer (Linux x86-64)`) = 1 success; run conclusion success. No ThreadSanitizer job is in that run.
- `qemu-64k.yml` runs only on PRs touching its own files and by dispatch; its latest run on record is 40166074438 (2026-10-25, PR branch ci/qemu-64k-pages, success). The 64 KiB row has therefore NOT been re-run at current main: stays an old ref.
- The macOS rows' cited run (39287647738 at cf67413) is superseded for `test`; the macos-latest `conformance controls` job has no completed result at dc332f9 (cancelled).

## Reruns at main dc332f9, read 2026-12-26T06:54Z

- `qemu-64k.yml`, dispatched 04:59Z, run 51899938286: 1 job, 1 success, run conclusion success. Question: does the 64 KiB row still pass at main? Yes at this ref, functional only, emulated aarch64 (not hardware), as the README row already says.
- `ci.yml` run 51471498301 rerun of the cancelled job (attempt 2): 23 jobs, 23 success, run conclusion success. Attempt 1 stays as recorded above (22 success, 1 cancelled, conclusion failure). Question: does `conformance controls (macos-latest)` complete green at dc332f9? Yes, once (job 160460850235); one pass is one sample.

## 64 KiB job contents (run 51899938286, job 160460836739)

7 test executables built for aarch64-unknown-linux-musl and run in the QEMU guest: conformance (7 tests), conformance_alloc (1), conformance_children (6), conformance_map_count (3), conformance_registry (1), conformance_tmpfs (2), the lib unit tests (98): 118 tests, 118 passed, 0 failed (read from the log's per-executable `test result` lines). `a_write_from_a_thread_that_blocks_the_fault_signals_is_fatal` is among the 6 children tests and passed.

## README agrees with the census (checked 2026-12-26)

The README's "Re-read at `main` `dc332f9`" paragraph was written from the job counts above and checked against them by hand: ci.yml 51471498301 attempt 2 = 23 of 23; bsd.yml 51471497664 = 3 of 3; qemu-64k.yml 51899938286 = 118 tests, 0 failed; sanitizers.yml 51772060838 = ASan success. Named check: the `gh run view --json jobs` counts in this file; there is no automated check that README run ids match CI.

## Reader trial round 1 (Sonnet, README only, 2026-12-26)

Verified against the README text and the jobs lists, kept: (1) line 63 said macOS is killed with SIGKILL and then that it hangs: fixed. (2) "no conformance controls job for macos-15-intel" next to a macos-15-intel hang looked contradictory: the hang was seen in macos-hang-hunt.yml, not ci.yml: fixed. (3) fatal-write, Miri, flush-merge and EFAULT claims had no test or job named: fixed or stated as absent. Not fixed, still open: the README does not explain `pool_pages`, `alias`, the `ptr` contract, the `flush` return type, Send/Sync, or what Windows does about blocked signals (not read by me yet: src/sys/windows.rs); crates.io status is not stated. Rejected as not a gap: the reader thought 2026-12-26 was in the future (it is today per `date -u`); 23 of 23 versus 22 plus 1 cancelled is explained in the text by attempt.

### Round 1 verified count (reader raw = 59 items, by the report's headings)

| Heading | raw | real, fixed | real, open | not a gap | duplicate | guess, open |
|---|---|---|---|---|---|---|
| 1 could not work out | 8 | 0 | 8 | 0 | 0 | 0 |
| 2 sounds proven, nothing to check | 11 | 4 | 4 | 3 | 0 | 0 |
| 3 disagreements or double readings | 15 | 3 | 4 | 7 | 1 | 0 |
| 4 could not interpret | 11 | 0 | 2 | 7 | 1 | 1 |
| 5 platforms trusted | 0 items | | | | | |
| 6 future or unmeasured | 14 | 0 | 0 | 11 | 3 | 0 |
| total | 59 | 7 | 18 | 28 | 5 | 1 |

7 + 18 + 28 + 5 + 1 = 59. After the "Using Region" section (commit following 20bf04e) 8 of the 18 open items are answered from the source: heading 1 (7 of 8): pool_pages (`src/region.rs:313`, formula `:335`), alias (`:316-318`, `Error::NoAlias` `:19`), the ptr contract (`:320-324`, alignment check `:331-333`), the flush return type and the Error variants as one item (`:620` `Vec<Range>`, `Range { offset, len }` in `src/range.rs:4-7`; five variants `:14-30`), Send and Sync (`:309-310`; flush takes `&mut self`), overhead (DESIGN "Performance targets" and `benches/perf.rs`, no CI result), crates.io (API: newest 0.1.41; control serde 1.0.230); heading 3 (1 of 4): arm versus Windows (vectored exception handler `src/sys/windows.rs:53`; `fault_signals_blocked` is `#[cfg(unix)]` `:285`). Not answered from heading 1: how `Scanner`, `diff` and `coalesce` are used. Still open (10 of 18): the Scanner/diff/coalesce usage, byte-exact and Scanner claims without a cited test, the TESTED definition (cases not listed), ASan run id in its sentence, "partial" undefined, the Harness column meaning, 113 vs 118 test counts, and the terms "conformance controls" and "typed skip". Trend to compare in round 2: real-open 18 before these answers, 10 after; raw 59.

## Reader trial round 2 (fresh Sonnet, README only, 2026-12-26, README at ec2855c)

Raw 48 items by the report's headings. Verified: real-fixed 0 (round 2 raised none of round 1's seven fixed items) + real-open 19 + not-a-gap 26 + duplicate 2 + guess-open 1 = 48.

| Heading | raw | real, open | not a gap | duplicate | guess, open |
|---|---|---|---|---|---|
| 1 could not work out | 8 | 4 (ptr type, alias creation, pool sizing, Scanner/diff/coalesce usage) | 4 | 0 | 0 |
| 2 nothing to check | 10 | 6 (byte-exact, Scanner no-OS, Send/Sync evidence, 65th-arm mutation run, pkgin 2 of 5, TESTED definition) | 4 | 0 | 0 |
| 3 double readings | 10 | 5 (Harness cell "still fatal", Harness column meaning, 64 KiB suites differ, "partial", which version is described) | 5 | 0 | 0 |
| 4 could not interpret | 11 | 4 (spike/conformance controls/hang-hunt, typed skip, why two buffers, "handler's message") | 5 | 1 | 1 (TCG, -cpu) |
| 5 platforms | 0 | | | | |
| 6 future or guess | 9 | 0 | 8 | 1 | 0 |
| total | 48 | 19 | 26 | 2 | 1 |

Trend: real-open 18 (round 1) -> 10 left after the round-1 answers -> 19 in round 2 (raw 59 -> 48). Of the 19, 9 are carried from the 10 still open after round 1 (Scanner/diff usage, byte-exact, Scanner no-OS, TESTED definition, "partial", Harness column, 64 KiB suites, conformance-controls term, typed skip); 10 are new, and most of the new ones are questions the new "Using Region" section made askable. After this round's edits (commit following ec2855c) five of the new ones are answered from source (so 5 of the 19 open items are now closed, 14 remain): ptr/signature (`src/region.rs:325-330`), two buffers (`:107`, reason not read), alias creation (unit tests, `:1025`), the handler's message (`src/sys/unix.rs:186`), and which version is described (head 0.1.65). Not a convergence yet: round 3 needed.

### Reader trial round 3 (README at 1ec157d, fresh Sonnet, README only, one pass)

Raw 56 = real-fixed 0 + real-open 34 + not-a-gap 17 + duplicate 4 + guess 1 (0+34+17+4+1 = 56). Classification is my judgment, one reader, one pass.
Real-open item numbers (reader's numbering): 1, 2, 3, 6, 7, 8, 9, 11, 12, 13, 16, 17, 19, 20, 21, 22, 28, 29, 30, 32, 33, 35, 37, 38, 40, 41, 43, 44, 45, 47, 48, 50, 52, 53.
Not a gap: 4, 10, 14, 15, 18, 23, 24, 25, 26, 31, 36, 39, 42, 46, 49, 54, 56. Duplicates: 5 (of 3), 27 (of 5), 51 (of 41), 55 (jargon, earlier rounds). Guess: 34.
Trend, real-open: 18 (raw 59), 19 (raw 48), 34 (raw 56). NOT converging: the answers added in 1ec157d (Scanner/diff usage, pool sizing, terms) raised new questions (what `base` means, whether `Scanner::new` copies, `Error` variant meanings, MSRV and dependencies, `fault_signals_blocked` semantics). Two are errors of mine: "in that same run" in the macOS note now points at the wrong run, and the 64 KiB row and the `dc332f9` line give different kernels and executable counts without saying why. Edits after this round are untrialled.

**Round 3 stopped (PM decision via pm-ants): stopped at 3 rounds, not converged. The real-open count rose (18, 19, 34) because each answer raised new questions; one reader per round; the edits below were not re-read by any reader.**

Fixed after round 3 (defects of mine): the macOS note named "that same run" wrongly, now run 39287647738 attempt 1, job 118179352523 (attempts 2 to 6 passed, so the run reads success; checked by `gh api .../attempts/N/jobs`); 64 KiB row (run 40165909272, job 121086781674, kernel 7.0.0-38, 5 executables, 113 tests) versus the `dc332f9` read (job 160460836739, kernel 7.0.0-56, 7 executables, 118 tests): the workflow installs the newest 64k kernel when it runs (`fetch-kernel.sh:10`), and `conformance_registry` and `conformance_tmpfs` came after #45.

Triage of the 34 real-open (reader numbering):

| Theme | Items | Disposition |
|---|---|---|
| Answerable in one sentence from source | 7 (offsets), 16 (odd pool rounds down), 19 (Error variants, std Error), 20 (Scanner copies), 21 (`base`), 35 (MSRV, dependencies), 40 (`fault_signals_blocked`), 3 (ROADMAP link) | fixed in README, file:line cited |
| Needs a run or a measurement | 29 (which skips ran where), 38 (`macos-26-arm64` vs `macos-latest`), 41 (JVM/Go chaining), 44 (map-count defaults), 45 (262144 vs 1,048,576 by image date), 52 (concurrency guarantee in prose), 53 (async-signal-safety) | not fixed; each stays a README gap until a run or a DESIGN read answers it |
| Out of scope for a measurements README | 1, 2, 6, 8, 9, 13, 17, 22, 50 | a quick start, signatures and rationale belong in docs.rs/DESIGN; README says what was measured |
| Evidence wording | 11, 12, 28, 30, 33, 37, 43, 48 | reworded in README (token list and its limit; line numbers pinned to `dc332f9`; TESTED exceptions; per-row results not in the jobs read; 64 KiB hardware UNVERIFIED; macOS cell says kill versus hang; `page_state` named; rows 14 and 28 open); untrialled |
| Wording fixed by the two error fixes | 32, 47 | executables 5 vs 7 and the wrong run pointer, above |
| Run-needing items | 29, 38, 41, 44, 45, 52, 53 | ROADMAP rows 31 to 37 with the command |
