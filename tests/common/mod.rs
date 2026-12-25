// SPDX-License-Identifier: MIT OR Apache-2.0
//! Shared helpers for the conformance suite (ported from the SDK lane's trap-conformance spike).
#![cfg(any(unix, windows))]
#![allow(
    dead_code,
    reason = "each test binary includes this module and uses only some of its helpers"
)]

use dirty_ranges::{Range, Region};
use memmap2::MmapMut;
use std::fs::OpenOptions;
use std::io::Read as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub fn page_size() -> usize {
    #[cfg(unix)]
    unsafe {
        libc::sysconf(libc::_SC_PAGESIZE) as usize
    }
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
        let mut info: SYSTEM_INFO = std::mem::zeroed();
        GetSystemInfo(&mut info);
        info.dwPageSize as usize
    }
}

/// A file-backed shared mapping, the shape the crate exists for.
pub struct Mapped {
    map: Option<MmapMut>,
    path: PathBuf,
    pub base: *mut u8,
    pub len: usize,
    pub page: usize,
}

unsafe impl Send for Mapped {}
unsafe impl Sync for Mapped {}

static COUNTER: AtomicU64 = AtomicU64::new(0);

impl Mapped {
    pub fn new(pages: usize) -> Mapped {
        // Diagnostic for ROADMAP rows 28/29: a test thread that already blocks a fault signal here (before any arm)
        // was started that way; printed only when nonzero, never changed.
        report_mask_if_blocked("new entry");
        let page = page_size();
        let len = pages * page;
        let path = std::env::temp_dir().join(format!(
            "dirty-ranges-conf-{}-{}.mem",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .unwrap();
        report_mask_if_blocked("after open");
        file.set_len(len as u64).unwrap();
        report_mask_if_blocked("after set_len");
        let mut map = unsafe { MmapMut::map_mut(&file).unwrap() };
        report_mask_if_blocked("after map");
        let base = map.as_mut_ptr();
        Mapped {
            map: Some(map),
            path,
            base,
            len,
            page,
        }
    }

    pub fn arm(&self, pool_pages: usize) -> Region {
        report_arm_entry_reads();
        #[cfg(dirty_ranges_conformance)]
        {
            use std::sync::atomic::Ordering::Relaxed;
            ARMED_BASE.store(self.base as usize, Relaxed);
            ARMED_PAGE.store(self.page, Relaxed);
            ARMED_PAGES.store(self.len / self.page, Relaxed);
            let mask = blocked_fault_signal_bits();
            ARMED_MASK.store(mask, Relaxed);
            // The control for the watchdog's mask line (ROADMAP row 28): a child prints the mask it arms with on
            // every run, passing ones too, so a hang's mask can be read against the mask of the runs that pass.
            if let Ok(label) = std::env::var("DIRTY_RANGES_CHILD") {
                eprintln!(
                    "dirty-ranges: ARM MASK row 28: case {label}: SIGSEGV blocked {}, SIGBUS blocked {} (bits {mask:#x}), thread {:?}",
                    mask & 1 != 0,
                    mask & 2 != 0,
                    std::thread::current().name()
                );
            }
        }
        match unsafe { Region::arm(self.base, self.len, pool_pages, None) } {
            Ok(region) => region,
            // A refusal is a failure, never a skip; the message says which fault signals this thread blocks.
            Err(e) => panic!(
                "Region::arm refused: {e:?}; arming thread {:?}: {}",
                std::thread::current().name(),
                mask_text(blocked_fault_signal_bits())
            ),
        }
    }

    pub fn live(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.base, self.len) }
    }

    pub fn store(&self, offset: usize, value: u8) {
        assert!(offset < self.len);
        unsafe { self.base.add(offset).write_volatile(value) };
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        // Windows cannot delete a file while it is mapped, so unmap first.
        drop(self.map.take());
        let _ = std::fs::remove_file(&self.path);
    }
}

/// The mapping most recently armed in this process, for the child watchdog (ROADMAP row 55).
#[cfg(dirty_ranges_conformance)]
static ARMED_BASE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(dirty_ranges_conformance)]
static ARMED_PAGE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(dirty_ranges_conformance)]
static ARMED_PAGES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Bit 0: SIGSEGV blocked, bit 1: SIGBUS blocked, on the thread that armed (the one that stores in the cases).
#[cfg(dirty_ranges_conformance)]
static ARMED_MASK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Which of SIGSEGV (bit 0) and SIGBUS (bit 1) the calling thread has blocked. A synchronous fault whose signal is
/// blocked is never handled: on macOS the faulting store is retried forever (ROADMAP row 27), the livelock the
/// row 28 dumps (page read-only, handler counters 0) look like. Not unix: 0.
fn blocked_fault_signal_bits() -> usize {
    #[cfg(unix)]
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        if libc::pthread_sigmask(libc::SIG_BLOCK, std::ptr::null(), &mut set) != 0 {
            return usize::MAX;
        }
        (libc::sigismember(&set, libc::SIGSEGV) == 1) as usize
            | ((libc::sigismember(&set, libc::SIGBUS) == 1) as usize) << 1
    }
    #[cfg(not(unix))]
    0
}

/// Row 28 diagnostic: prints the calling thread's mask with the step name, only when a fault signal is blocked.
/// It only reads; it never changes the mask (board 737 A).
fn report_mask_if_blocked(step: &str) {
    let bits = blocked_fault_signal_bits();
    if bits != 0 {
        eprintln!(
            "dirty-ranges: MASK AT {step} row 28: thread {:?}: {}",
            std::thread::current().name(),
            mask_text(bits)
        );
    }
}

/// Row 28 diagnostic at `arm` entry: reads the mask three times, `pthread_sigmask`, `sigprocmask`, `pthread_sigmask`
/// again, and prints all three when any shows a blocked fault signal. It only reads (board 737 A).
fn report_arm_entry_reads() {
    #[cfg(unix)]
    {
        let first = blocked_fault_signal_bits();
        let via_sigprocmask = unsafe {
            let mut set: libc::sigset_t = std::mem::zeroed();
            if libc::sigprocmask(libc::SIG_BLOCK, std::ptr::null(), &mut set) != 0 {
                usize::MAX
            } else {
                (libc::sigismember(&set, libc::SIGSEGV) == 1) as usize
                    | ((libc::sigismember(&set, libc::SIGBUS) == 1) as usize) << 1
            }
        };
        let again = blocked_fault_signal_bits();
        if first != 0 || via_sigprocmask != 0 || again != 0 {
            eprintln!(
                "dirty-ranges: MASK AT arm entry reads row 28: thread {:?}: pthread_sigmask {first:#x}, sigprocmask {via_sigprocmask:#x}, pthread_sigmask again {again:#x}",
                std::thread::current().name()
            );
        }
    }
}

/// `blocked_fault_signal_bits` as text for the `CHILD MASK` lines and for a refused arm's panic.
fn mask_text(bits: usize) -> String {
    format!(
        "SIGSEGV blocked {}, SIGBUS blocked {} (bits {bits:#x})",
        bits & 1 != 0,
        bits & 2 != 0
    )
}

/// The installed action for SIGSEGV and SIGBUS, as text: handler address, flags, and whether it is the default.
#[cfg(dirty_ranges_conformance)]
fn fault_signal_actions() -> String {
    #[cfg(unix)]
    unsafe {
        let mut out = String::new();
        for (name, sig) in [("SIGSEGV", libc::SIGSEGV), ("SIGBUS", libc::SIGBUS)] {
            let mut act: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(sig, std::ptr::null(), &mut act) != 0 {
                out.push_str(&format!("  {name}: sigaction query failed\n"));
                continue;
            }
            let h = act.sa_sigaction;
            let kind = if h == libc::SIG_DFL {
                "default"
            } else if h == libc::SIG_IGN {
                "ignore"
            } else {
                "handler"
            };
            out.push_str(&format!(
                "  {name}: {kind} {h:#x} flags {:#x}\n",
                act.sa_flags
            ));
        }
        out
    }
    #[cfg(not(unix))]
    String::from("  fault signal actions: not unix\n")
}

/// A child case that has run until `after` before its parent's limit kills it is stuck: print, per page of the
/// last armed mapping, the handler's counters and the protection the OS reports now, then abort, so the
/// failure carries the state of the livelock instead of only the parent's `sample` of it. A page whose
/// counters show many faults and dirty-resumes while the OS says it is read-only (or the reverse) is the
/// livelock (ROADMAP row 55; `errno_restore_control` on macos-15-intel, run 50175414650).
#[cfg(dirty_ranges_conformance)]
fn spawn_child_watchdog(label: String, after: Duration) {
    use dirty_ranges::conformance_hooks::{CAPTURES, CLAIMS, DIAG_PAGES, DIRTY_RESUMES, FAULTS};
    use std::sync::atomic::Ordering::Relaxed;
    std::thread::spawn(move || {
        std::thread::sleep(after);
        let (base, page, pages) = (
            ARMED_BASE.load(Relaxed),
            ARMED_PAGE.load(Relaxed),
            ARMED_PAGES.load(Relaxed),
        );
        let mut s = format!(
            "dirty-ranges: CHILD WATCHDOG row 55: case {label} still running after {after:?}; last armed mapping {base:#x}, {pages} pages of {page}\n"
        );
        for p in 0..pages.min(DIAG_PAGES) {
            s.push_str(&format!(
                "  page {p}: faults {} captures {} dirty_resumes {} claims {}, OS protection {}\n",
                FAULTS[p].load(Relaxed),
                CAPTURES[p].load(Relaxed),
                DIRTY_RESUMES[p].load(Relaxed),
                CLAIMS[p].load(Relaxed),
                os_protection(base + p * page)
            ));
        }
        let mask = ARMED_MASK.load(Relaxed);
        s.push_str(&format!(
            "  arming thread had blocked: SIGSEGV {}, SIGBUS {} (bits {mask:#x})\n",
            mask & 1 != 0,
            mask & 2 != 0
        ));
        s.push_str(&fault_signal_actions());
        eprintln!("{s}");
        std::process::abort();
    });
}

/// What the OS says the protection of the page at `addr` is right now (ROADMAP row 55 diagnostic): `rwx`-style,
/// or why it is unknown. macOS asks the Mach VM, Linux reads `/proc/self/maps`; elsewhere it is unknown.
pub fn os_protection(addr: usize) -> String {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            static mach_task_self_: u32;
            fn mach_vm_region(
                target: u32,
                address: *mut u64,
                size: *mut u64,
                flavor: i32,
                info: *mut i32,
                count: *mut u32,
                object_name: *mut u32,
            ) -> i32;
        }
        let mut address = addr as u64;
        let mut size = 0u64;
        let mut info = [0i32; 16];
        let mut count = 9u32; // VM_REGION_BASIC_INFO_COUNT_64
        let mut object = 0u32;
        // SAFETY: plain out-parameters of the right shape (`vm_region_basic_info_64`, flavor 9).
        let kr = unsafe {
            mach_vm_region(
                mach_task_self_,
                &mut address,
                &mut size,
                9,
                info.as_mut_ptr(),
                &mut count,
                &mut object,
            )
        };
        if kr != 0 {
            return format!("mach_vm_region failed ({kr})");
        }
        if address > addr as u64 {
            return "unmapped".to_string();
        }
        let (p, m) = (info[0], info[1]);
        let bits = |v: i32| {
            format!(
                "{}{}{}",
                if v & 1 != 0 { 'r' } else { '-' },
                if v & 2 != 0 { 'w' } else { '-' },
                if v & 4 != 0 { 'x' } else { '-' }
            )
        };
        format!("{} (max {})", bits(p), bits(m))
    }
    #[cfg(target_os = "linux")]
    {
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
        for line in maps.lines() {
            let mut it = line.split_whitespace();
            let (Some(range), Some(perms)) = (it.next(), it.next()) else {
                continue;
            };
            if let Some((a, b)) = range.split_once('-')
                && let (Ok(a), Ok(b)) = (usize::from_str_radix(a, 16), usize::from_str_radix(b, 16))
                && (a..b).contains(&addr)
            {
                return perms.to_string();
            }
        }
        "not in /proc/self/maps".to_string()
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = addr;
        "unknown on this OS".to_string()
    }
}

/// Copy the live bytes at `ranges` into `mirror`. After the writers stop and one final flush, `mirror`
/// equals the live bytes exactly when no write was missed.
pub fn apply(mirror: &mut [u8], live: &[u8], ranges: &[Range]) {
    for r in ranges {
        mirror[r.offset..r.offset + r.len].copy_from_slice(&live[r.offset..r.offset + r.len]);
    }
}

pub fn rnd(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// The calling thread's last OS error (`errno`, or `GetLastError` on Windows).
pub fn get_os_error() -> i32 {
    #[cfg(unix)]
    unsafe {
        *errno_ptr()
    }
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::Foundation::GetLastError() as i32
    }
}

pub fn set_os_error(value: i32) {
    #[cfg(unix)]
    unsafe {
        *errno_ptr() = value
    }
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::Foundation::SetLastError(value as u32)
    }
}

#[cfg(unix)]
fn errno_ptr() -> *mut libc::c_int {
    unsafe {
        #[cfg(target_os = "linux")]
        return libc::__errno_location();
        #[cfg(target_os = "android")]
        return libc::__errno();
        #[cfg(any(
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "dragonfly"
        ))]
        return libc::__error();
        #[cfg(any(target_os = "netbsd", target_os = "openbsd"))]
        return libc::__errno();
    }
}

/// How a child-process case ended.
#[derive(Debug)]
pub enum Outcome {
    /// The body returned and printed the success marker.
    Passed { output: String },
    /// The process ended without the marker: killed by a signal, aborted, or a failed assertion.
    Died {
        signal: Option<i32>,
        code: Option<i32>,
        output: String,
    },
    /// It did not finish within the time limit and was killed.
    Hung { output: String },
}

impl Outcome {
    pub fn output(&self) -> &str {
        match self {
            Outcome::Passed { output }
            | Outcome::Died { output, .. }
            | Outcome::Hung { output } => output,
        }
    }

    /// Ended by the fault itself: the signal a fault raises on Unix (SIGSEGV 11, or SIGBUS: 7 on Linux, 10 on
    /// macOS and the BSDs), or the access-violation exit code on Windows.
    pub fn died_by_fault(&self) -> bool {
        #[cfg(unix)]
        return matches!(
            self,
            Outcome::Died {
                signal: Some(11 | 10 | 7),
                ..
            }
        );
        #[cfg(windows)]
        return matches!(self, Outcome::Died { code: Some(c), .. } if *c as u32 == 0xC000_0005);
    }
}

const MARKER: &str = "CASE-BODY-FINISHED";

/// Where a hung child is stuck, for the failure message: macOS `sample` (the runner lets it read our own
/// children); empty elsewhere.
fn hang_stacks(pid: u32) -> String {
    #[cfg(target_os = "macos")]
    {
        Command::new("sample")
            .args([&pid.to_string(), "3"])
            .output()
            .map(|o| {
                format!(
                    "\n---- sample {pid} ----\n{}{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                )
            })
            .unwrap_or_else(|e| format!("\n---- sample {pid} failed to start: {e} ----\n"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = pid;
        String::new()
    }
}

/// Run `body` in a child process (some cases must die, and the fault handler is process-global).
///
/// `test_name` is the calling `#[test]` function; `label` names this case within it (a test may run several).
/// In the parent this re-runs the test binary filtered to that one test, with an environment variable naming
/// the label, and reports how the child ended. In the child (the variable is set) it runs `body` only if
/// `label` matches, prints a marker when `body` returns, and yields `None`, so the caller can tell it is the
/// child and skip its assertions.
pub fn in_child(
    test_name: &str,
    label: &str,
    limit: Duration,
    body: impl FnOnce(),
) -> Option<Outcome> {
    if let Ok(wanted) = std::env::var("DIRTY_RANGES_CHILD") {
        if wanted == label {
            // Where the blocked fault signals of row 28 come from: the mask at the first line the child's test code
            // runs, and again after the watchdog thread is spawned, to read against the mask at arm.
            #[cfg(dirty_ranges_conformance)]
            eprintln!(
                "dirty-ranges: CHILD MASK row 28: case {label}: at child entry: {}, thread {:?}",
                mask_text(blocked_fault_signal_bits()),
                std::thread::current().name()
            );
            // Not for the cases that hang by design: the blocked-signal write (macOS) and the allocator deadlock
            // control (20 s limit).
            #[cfg(dirty_ranges_conformance)]
            if limit >= Duration::from_secs(60) && !label.contains("blocks_the_fault_signals") {
                spawn_child_watchdog(label.to_string(), limit - Duration::from_secs(15));
            }
            #[cfg(dirty_ranges_conformance)]
            eprintln!(
                "dirty-ranges: CHILD MASK row 28: case {label}: before body: {}",
                mask_text(blocked_fault_signal_bits())
            );
            body();
            println!("{MARKER}");
        }
        return None;
    }
    let exe = std::env::current_exe().unwrap();
    let mut child = Command::new(exe)
        .args(["--exact", test_name, "--nocapture", "--test-threads=1"])
        .env("DIRTY_RANGES_CHILD", label)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Drain both pipes on threads so a chatty child cannot block on a full pipe while we poll.
    let mut out = child.stdout.take().unwrap();
    let mut err = child.stderr.take().unwrap();
    let t_out = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        s
    });
    let t_err = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = err.read_to_string(&mut s);
        s
    });
    let start = Instant::now();
    let mut stacks = String::new();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if start.elapsed() > limit {
            stacks = hang_stacks(child.id());
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let mut output = t_out.join().unwrap();
    output.push_str(&t_err.join().unwrap());
    output.push_str(&stacks);
    // A passing child's output is dropped, so its `ARM MASK` line (0.1.62) never reached a log: only hung cases
    // showed a mask, with nothing to read it against. Echo it for every child, passing ones included (row 28).
    #[cfg(dirty_ranges_conformance)]
    for line in output.lines().filter(|l| l.contains("MASK row 28")) {
        eprintln!("{line}");
    }
    Some(match status {
        None => Outcome::Hung { output },
        Some(st) if output.contains(MARKER) && st.success() => Outcome::Passed { output },
        Some(st) => {
            #[cfg(unix)]
            let signal = std::os::unix::process::ExitStatusExt::signal(&st);
            #[cfg(windows)]
            let signal = None;
            Outcome::Died {
                signal,
                code: st.code(),
                output,
            }
        }
    })
}
