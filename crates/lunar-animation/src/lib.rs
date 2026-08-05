//! Animation engine for LunarOS.
//!
//! This crate provides animation support including easing
//! functions, timeline management, and smooth transitions.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Easing function type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EasingFunction {
    /// Linear easing.
    Linear,
    /// Ease-in easing.
    EaseIn,
    /// Ease-out easing.
    EaseOut,
    /// Ease-in-out easing.
    EaseInOut,
}

/// Animation timeline.
pub struct AnimationTimeline {
    /// The animation duration in milliseconds.
    pub duration_ms: u32,
    /// The easing function.
    pub easing: EasingFunction,
}

/// Initializes the animation engine.
pub fn init() {
    log::info!("Animation engine initialized");
}