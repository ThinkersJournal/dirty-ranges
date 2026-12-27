// SPDX-License-Identifier: MIT OR Apache-2.0
//! Detect which byte ranges of a memory region changed.
//!
//! The design is in `docs/DESIGN.md`. Safe core: range coalescing, the byte diff, the per-page state machine
//! and scan mode over byte slices. On Unix and Windows, `Region` adds page-fault trapping; the README table says which
//! platforms are tested.
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

mod diff;
mod page_state;
mod range;
#[cfg(any(unix, windows))]
#[expect(
    unsafe_code,
    reason = "page-fault trapping needs signal handlers and raw pointers; see docs/DESIGN.md"
)]
mod region;
mod scan;
#[cfg(any(unix, windows))]
#[expect(
    unsafe_code,
    reason = "OS primitives: mprotect, signal handlers, raw pointers; see docs/DESIGN.md"
)]
mod sys;

/// Test hooks for the conformance suite: switches that make the crate misbehave on purpose, so each
/// conformance case can show it fails when the property it checks is broken. Compiled only with
/// `RUSTFLAGS="--cfg dirty_ranges_conformance"`; never part of a normal build.
#[cfg(all(any(unix, windows), dirty_ranges_conformance))]
#[doc(hidden)]
pub mod conformance_hooks {
    use std::sync::atomic::AtomicBool;
    /// The handler allocates (breaks the no-allocation rule).
    pub static ALLOC_IN_HANDLER: AtomicBool = AtomicBool::new(false);
    /// The handler sets `errno` to `EIO` before returning.
    pub static CLOBBER_ERRNO: AtomicBool = AtomicBool::new(false);
    /// The handler does not restore `errno`.
    pub static NO_ERRNO_RESTORE: AtomicBool = AtomicBool::new(false);
    /// The handler's `mprotect` is reported as failed.
    pub static FAIL_PROTECT: AtomicBool = AtomicBool::new(false);
    /// `flush` skips re-protecting the pages it claimed.
    pub static SKIP_FLUSH_PROTECT: AtomicBool = AtomicBool::new(false);

    /// Pages the per-page diagnostic counters below cover (ROADMAP row 55 hang diagnostic; atomics only, so
    /// the handler may bump them).
    pub const DIAG_PAGES: usize = 64;
    use std::sync::atomic::{AtomicU64, Ordering};
    macro_rules! counters {
        ($($(#[$m:meta])* $name:ident),*) => {$(
            $(#[$m])*
            pub static $name: [AtomicU64; DIAG_PAGES] = [const { AtomicU64::new(0) }; DIAG_PAGES];
        )*};
    }
    counters!(
        /// Faults the handler took on each page.
        FAULTS,
        /// Faults that found the page already `Dirty` (the handler just resumed).
        DIRTY_RESUMES,
        /// Faults that captured the page (`Clean` to `Dirty`).
        CAPTURES,
        /// Times a flush claimed the page.
        CLAIMS
    );
    /// Add one to a page's counter; pages past `DIAG_PAGES` are not counted.
    pub fn bump(counter: &[AtomicU64; DIAG_PAGES], page: usize) {
        if let Some(c) = counter.get(page) {
            c.fetch_add(1, Ordering::Relaxed);
        }
    }
}

pub use diff::diff;
pub use page_state::{PageState, State};
pub use range::{Range, coalesce};
pub use scan::{ScanError, Scanner};

#[cfg(unix)]
pub use region::fault_signals_blocked;
#[cfg(any(unix, windows))]
pub use region::{Error, Mode, Region};
