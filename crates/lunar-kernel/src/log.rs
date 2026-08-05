//! Kernel logging module.
//!
//! This module provides kernel-level logging infrastructure for
//! LunarOS. It supports:
//! - Multiple log levels (error, warn, info, debug, trace)
//! - Ring buffer for log storage
//! - Serial port output for early boot logging
//! - Console output for interactive debugging
//! - Log filtering by module and level
//!
//! # Design
//!
//! The logger uses a lock-free ring buffer for high-performance
//! logging. Log entries are written to the console and serial
//! port simultaneously. The ring buffer allows log retrieval
//! after a crash or reboot.

use core::fmt;

/// Log level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// Error level.
    Error,
    /// Warning level.
    Warn,
    /// Info level.
    Info,
    /// Debug level.
    Debug,
    /// Trace level.
    Trace,
}

/// Log entry.
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// The log level.
    pub level: LogLevel,
    /// The module name.
    pub module: &'static str,
    /// The log message.
    pub message: &'static str,
    /// The file where the log was generated.
    pub file: &'static str,
    /// The line number.
    pub line: u32,
}

/// Initializes the kernel logger.
pub fn init() {
    log::info!("Kernel logger initialized");
}

/// Logs a message at the given level.
pub fn log(level: LogLevel, module: &str, message: &str) {
    let level_str = match level {
        LogLevel::Error => "ERROR",
        LogLevel::Warn => "WARN",
        LogLevel::Info => "INFO",
        LogLevel::Debug => "DEBUG",
        LogLevel::Trace => "TRACE",
    };
    let _ = level_str;
    let _ = module;
    let _ = message;
    unsafe {
        lunar_hal::serial::write_str("[");
        lunar_hal::serial::write_str(level_str);
        lunar_hal::serial::write_str("] ");
        lunar_hal::serial::write_str(module);
        lunar_hal::serial::write_str(": ");
        lunar_hal::serial::write_str(message);
        lunar_hal::serial::write_str("\r\n");
    }
}

/// Macro for error-level logging.
#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        log::error!($($arg)*)
    };
}

/// Macro for warn-level logging.
#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        log::warn!($($arg)*)
    };
}

/// Macro for info-level logging.
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        log::info!($($arg)*)
    };
}

/// Macro for debug-level logging.
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        log::debug!($($arg)*)
    };
}

/// Macro for trace-level logging.
#[macro_export]
macro_rules! trace {
    ($($arg:tt)*) => {
        log::trace!($($arg)*)
    };
}