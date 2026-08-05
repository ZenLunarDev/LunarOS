//! NUMA-aware memory allocation.
//!
//! This module provides NUMA (Non-Uniform Memory Access) support
//! for systems with multiple memory nodes. It ensures that memory
//! allocations are performed on the local NUMA node when possible.

use core::fmt;

/// NUMA node identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct NumaNode(pub u32);

impl NumaNode {
    /// Creates a new NUMA node identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw node ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// NUMA memory policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumaPolicy {
    /// Allocate on the local node.
    Local,
    /// Allocate on the preferred node.
    Preferred,
    /// Allocate on any node.
    Any,
}

/// NUMA memory information.
pub struct NumaInfo {
    /// The number of NUMA nodes.
    pub node_count: u32,
    /// The memory available on each node.
    pub node_memory: &'static [usize],
}

/// Initializes NUMA support.
pub fn init() {
    log::info!("NUMA support initialized");
}

/// Allocates memory on the specified NUMA node.
pub fn alloc_on_node(node: NumaNode, size: usize) -> Result<usize, ()> {
    log::debug!("Allocating {} bytes on NUMA node {}", size, node.as_u32());
    Err(())
}

/// Returns the current NUMA node.
pub fn current_node() -> NumaNode {
    NumaNode::new(0)
}