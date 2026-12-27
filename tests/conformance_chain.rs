// SPDX-License-Identifier: MIT OR Apache-2.0
//! README "Handler" bullet: a fault that is not in a tracked region goes to the `SIGSEGV` handler that was
//! installed before ours. Own test binary (own process): the crate installs its handler once per process, at the
//! first `Region::arm`, and this test needs a handler of its own to be there first.
//!
//! The earlier handler here makes one `PROT_NONE` page writable and sets a flag. If our handler did not chain,
//! the store would fault again forever, so a watchdog thread ends the process with a message naming the test.
#![cfg(unix)]

use dirty_ranges::Region;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

static EARLIER_RAN: AtomicBool = AtomicBool::new(false);
static OUTSIDE_PAGE: AtomicUsize = AtomicUsize::new(0);
static OUTSIDE_LEN: AtomicUsize = AtomicUsize::new(0);

extern "C" fn earlier_handler(
    _sig: libc::c_int,
    _info: *mut libc::siginfo_t,
    _ctx: *mut libc::c_void,
) {
    // Async-signal context: atomics and `mprotect` only.
    EARLIER_RAN.store(true, Ordering::SeqCst);
    // SAFETY: the page and length were stored before the first store to the page; `mprotect` takes no pointers
    // that must stay valid beyond the call.
    unsafe {
        libc::mprotect(
            OUTSIDE_PAGE.load(Ordering::SeqCst) as *mut libc::c_void,
            OUTSIDE_LEN.load(Ordering::SeqCst),
            libc::PROT_READ | libc::PROT_WRITE,
        );
    }
}

fn map(len: usize, prot: libc::c_int) -> *mut u8 {
    // SAFETY: an anonymous private mapping with no address hint.
    let p = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            len,
            prot,
            libc::MAP_PRIVATE | libc::MAP_ANON,
            -1,
            0,
        )
    };
    assert_ne!(p, libc::MAP_FAILED, "mmap failed");
    p.cast()
}

#[test]
fn a_fault_outside_every_region_reaches_the_handler_installed_before_ours() {
    // 64 KiB is whole pages for every page size we support (4, 16 and 64 KiB).
    let len = 1 << 16;

    // 1. Install our own SIGSEGV and SIGBUS handlers FIRST, before any Region exists.
    // SAFETY: a zeroed `sigaction` with a handler, an empty mask and SA_SIGINFO is a valid argument.
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = earlier_handler as *const () as usize;
        sa.sa_flags = libc::SA_SIGINFO;
        libc::sigemptyset(&mut sa.sa_mask);
        assert_eq!(libc::sigaction(libc::SIGSEGV, &sa, std::ptr::null_mut()), 0);
        assert_eq!(libc::sigaction(libc::SIGBUS, &sa, std::ptr::null_mut()), 0);
    }

    // 2. A page that is in no region and starts unwritable.
    let outside = map(len, libc::PROT_NONE);
    OUTSIDE_PAGE.store(outside as usize, Ordering::SeqCst);
    OUTSIDE_LEN.store(len, Ordering::SeqCst);

    // 3. Arm a region: this installs the crate's handler and saves ours as the previous one.
    let tracked = map(len, libc::PROT_READ | libc::PROT_WRITE);
    // SAFETY: a live anonymous mapping of whole pages that outlives the region (unmapped after it is dropped);
    // no alias; nothing reads into it from the OS.
    let mut region = unsafe { Region::arm(tracked, len, 4, None) }.expect("arm");

    // Watchdog: without chaining the store below faults forever.
    let done = std::sync::Arc::new(AtomicBool::new(false));
    let watch = done.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(10));
        if !watch.load(Ordering::SeqCst) {
            // Written with `write(2)` because the test harness captures `eprintln!` and `exit` skips its flush.
            let msg = b"FAIL a_fault_outside_every_region_reaches_the_handler_installed_before_ours: the earlier handler never ran\n";
            // SAFETY: `msg` is a valid buffer of `msg.len()` bytes.
            unsafe { libc::write(2, msg.as_ptr().cast(), msg.len()) };
            std::process::exit(3);
        }
    });

    // 4. Control: a store inside the region is tracked and does NOT reach the earlier handler.
    // SAFETY: inside the live tracked mapping.
    unsafe { tracked.write_volatile(1) };
    assert!(
        !EARLIER_RAN.load(Ordering::SeqCst),
        "a fault inside the region reached the earlier handler"
    );
    let ranges = region.flush();
    assert_eq!(
        ranges.len(),
        1,
        "the tracked store was not reported: {ranges:?}"
    );

    // 5. The fault outside every region must reach the earlier handler, which makes the page writable.
    // SAFETY: the page is mapped; the earlier handler makes it writable before the store re-executes.
    unsafe { outside.write_volatile(7) };
    done.store(true, Ordering::SeqCst);
    assert!(
        EARLIER_RAN.load(Ordering::SeqCst),
        "the store succeeded without the earlier handler running"
    );
    // SAFETY: the page is now readable and writable.
    assert_eq!(unsafe { outside.read_volatile() }, 7);

    // 6. The region still tracks after chaining.
    // SAFETY: inside the live tracked mapping.
    unsafe { tracked.add(8).write_volatile(2) };
    assert_eq!(
        region.flush().len(),
        1,
        "the region stopped tracking after a chained fault"
    );

    drop(region);
    // SAFETY: both mappings were created above with `len` bytes and nothing uses them now.
    unsafe {
        libc::munmap(tracked.cast(), len);
        libc::munmap(outside.cast(), len);
    }
}
