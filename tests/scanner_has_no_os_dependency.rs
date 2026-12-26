//! README: "`Scanner` (scan mode over byte slices) is safe code with no OS dependency."
//!
//! The safe-code half is the crate's `#![deny(unsafe_code)]`. This test pins the other half by reading the three
//! modules `Scanner` is built from (`scan.rs`, `diff.rs`, `range.rs`; `scan.rs` uses only `crate::{Range, diff}`) and
//! failing if any names an OS API, an OS-gated item or `unsafe`. It is a textual check, not a link-level one: it
//! cannot see a dependency pulled in through a macro or a new `use`, so a module added to that list must be added
//! here (the known-bad is a libc call in `scan.rs`).

use std::path::PathBuf;

const MODULES: [&str; 3] = ["scan.rs", "diff.rs", "range.rs"];
const FORBIDDEN: [&str; 10] = [
    "libc",
    "windows_sys",
    "std::os",
    "std::fs",
    "std::process",
    "cfg(unix",
    "cfg(windows",
    "cfg(target_os",
    "unsafe",
    "extern \"",
];

fn source(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "src", name].iter().collect();
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The forbidden tokens `text` contains, one per hit.
fn hits(text: &str) -> Vec<&'static str> {
    FORBIDDEN
        .iter()
        .copied()
        .filter(|t| text.contains(t))
        .collect()
}

#[test]
fn the_scanner_modules_name_no_os_api() {
    for m in MODULES {
        assert_eq!(
            hits(&source(m)),
            Vec::<&str>::new(),
            "src/{m} names an OS API or unsafe"
        );
    }
}

/// Positive control: the checker does find a forbidden token, and finds one in a real OS-facing module.
#[test]
fn the_check_can_see_what_it_forbids() {
    assert_eq!(
        hits("fn f() { unsafe { libc::getpid(); } }"),
        vec!["libc", "unsafe"]
    );
    assert!(
        !hits(&source("region.rs")).is_empty(),
        "region.rs is OS-facing and must trip the check"
    );
}
