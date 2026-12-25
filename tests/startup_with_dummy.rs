// SPDX-License-Identifier: MIT OR Apache-2.0
//! Experiment for ROADMAP row 28 (not dispatched): does the intel arm refusal depend on a start-up window of the
//! test process? This binary runs a dummy test that sorts first, then six arm tests. Each arm test only maps
//! and arms, so a refusal names the mask through the harness panic.
#![cfg(unix)]

mod common;

use common::*;

#[test]
fn a_dummy_first_test() {
    assert_eq!(1 + 1, 2);
}

#[test]
fn arm_1() {
    let m = Mapped::new(2);
    let _region = m.arm(4);
}

#[test]
fn arm_2() {
    let m = Mapped::new(2);
    let _region = m.arm(4);
}

#[test]
fn arm_3() {
    let m = Mapped::new(2);
    let _region = m.arm(4);
}

#[test]
fn arm_4() {
    let m = Mapped::new(2);
    let _region = m.arm(4);
}

#[test]
fn arm_5() {
    let m = Mapped::new(2);
    let _region = m.arm(4);
}

#[test]
fn arm_6() {
    let m = Mapped::new(2);
    let _region = m.arm(4);
}
