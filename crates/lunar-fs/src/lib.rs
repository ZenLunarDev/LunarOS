//! LunarFS: 64-bit journaling filesystem with COW support.
//!
//! LunarFS is the native filesystem for LunarOS. It is designed
//! for modern storage devices and provides:
//! - 64-bit addressing for large volumes
//! - Journaling for crash consistency
//! - Copy-on-write support for snapshots
//! - ACL support for access control
//! - Fast metadata operations
//! - SSD-optimized layout
//!
//! # Design
//!
//! LunarFS uses a B+ tree structure for directory and file
//! metadata. The filesystem is organized into:
//!
//! 1. **Superblock** — Filesystem metadata and parameters
//! 2. **Journal** — Write-ahead log for crash consistency
//! 3. **Extent Tree** — File data extent mapping
//! 4. **Directory Tree** — B+ tree for directory entries
//! 5. **Inode Table** — File metadata and attributes
//! 6. **Block Group Descriptors** — Physical layout information
//!
//! # Copy-on-Write
//!
//! LunarFS supports copy-on-write semantics for file modifications.
//! When a file is modified, new blocks are allocated and the
//! extent tree is updated to point to the new blocks. The old
//! blocks are freed only after the transaction is committed.
//!
//! This enables efficient snapshotting and rollback capabilities.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

pub mod vfs;
pub mod lunarfs;
pub mod inode;
pub mod block;

/// Inode number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct InodeNumber(pub u64);

impl InodeNumber {
    /// Creates a new inode number.
    pub const fn new(num: u64) -> Self {
        Self(num)
    }

    /// Returns the raw inode number.
    pub const fn as_u64(&self) -> u64 {
        self.0
    }
}

/// File type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    /// Regular file.
    Regular,
    /// Directory.
    Directory,
    /// Symbolic link.
    Symlink,
    /// Block device.
    BlockDevice,
    /// Character device.
    CharacterDevice,
    /// FIFO.
    Fifo,
    /// Socket.
    Socket,
}

/// File permissions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilePermissions {
    /// Whether the file is readable by owner.
    pub owner_read: bool,
    /// Whether the file is writable by owner.
    pub owner_write: bool,
    /// Whether the file is executable by owner.
    pub owner_execute: bool,
    /// Whether the file is readable by group.
    pub group_read: bool,
    /// Whether the file is writable by group.
    pub group_write: bool,
    /// Whether the file is executable by group.
    pub group_execute: bool,
    /// Whether the file is readable by others.
    pub other_read: bool,
    /// Whether the file is writable by others.
    pub other_write: bool,
    /// Whether the file is executable by others.
    pub other_execute: bool,
}

/// File metadata.
#[derive(Debug, Clone)]
pub struct FileMetadata {
    /// The inode number.
    pub inode: InodeNumber,
    /// The file type.
    pub file_type: FileType,
    /// The file size in bytes.
    pub size: u64,
    /// The file permissions.
    pub permissions: FilePermissions,
    /// The creation timestamp.
    pub created: u64,
    /// The modification timestamp.
    pub modified: u64,
    /// The access timestamp.
    pub accessed: u64,
}

/// File descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileDescriptor(pub u32);

impl FileDescriptor {
    /// Creates a new file descriptor.
    pub const fn new(fd: u32) -> Self {
        Self(fd)
    }

    /// Returns the raw file descriptor.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// File open flags.
bitflags::bitflags! {
    /// Flags for opening a file.
    pub struct OpenFlags: u32 {
        /// Read only.
        const READ_ONLY = 0x0000;
        /// Write only.
        const WRITE_ONLY = 0x0001;
        /// Read and write.
        const READ_WRITE = 0x0002;
        /// Create file if it doesn't exist.
        const CREATE = 0x0100;
        /// Truncate file to zero length.
        const TRUNCATE = 0x0200;
        /// Append mode.
        const APPEND = 0x0400;
        /// Non-blocking.
        const NONBLOCK = 0x0800;
    }
}

/// Seek whence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekWhence {
    /// Seek from the beginning of the file.
    Set,
    /// Seek from the current position.
    Current,
    /// Seek from the end of the file.
    End,
}

/// Initializes the filesystem.
pub fn init() {
    log::info!("LunarFS initialized");
}

/// Mounts a filesystem.
pub fn mount(device_id: u32, mount_point: &str) -> Result<(), ()> {
    log::debug!("Mounting filesystem on device {} at {}", device_id, mount_point);
    Ok(())
}

/// Opens a file.
pub fn open(path: &str) -> Result<InodeNumber, ()> {
    log::debug!("Opening file: {}", path);
    Err(())
}

/// Reads data from a file.
pub fn read(inode: InodeNumber, offset: u64, buffer: &mut [u8]) -> Result<usize, ()> {
    log::debug!("Reading from inode {}", inode.as_u64());
    Err(())
}

/// Writes data to a file.
pub fn write(inode: InodeNumber, offset: u64, buffer: &[u8]) -> Result<usize, ()> {
    log::debug!("Writing to inode {}", inode.as_u64());
    Err(())
}

/// Closes a file.
pub fn close(inode: InodeNumber) -> Result<(), ()> {
    log::debug!("Closing inode {}", inode.as_u64());
    Ok(())
}

pub use vfs::{FileHandle, VfsOps};
pub use lunarfs::{Inode, Superblock};
