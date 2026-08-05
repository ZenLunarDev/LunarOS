//! Testing framework for LunarOS.
//!
//! This crate provides a testing framework for both kernel
//! and userspace code, including unit tests, integration
//! tests, and stress tests.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Test result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestResult {
    /// The test passed.
    Passed,
    /// The test failed.
    Failed,
    /// The test was skipped.
    Skipped,
}

/// Test case.
pub struct TestCase {
    /// The test name.
    pub name: &'static str,
    /// The test function.
    pub test_fn: fn() -> TestResult,
}

/// Initializes the testing framework.
pub fn init() {
    log::info!("Testing framework initialized");
}

/// Runs a test case.
pub fn run_test(test: &TestCase) -> TestResult {
    log::debug!("Running test: {}", test.name);
    (test.test_fn)()
}