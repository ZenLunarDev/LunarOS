//! Virtual File System (VFS) for LunarOS.
//!
//! The VFS provides a unified interface for all filesystems in LunarOS.
//! It abstracts away the underlying filesystem implementation and
//! provides a consistent API for file operations.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use alloc::vec::Vec;
use core::fmt;

use crate::{FileDescriptor, FileMetadata, FilePermissions, FileType, InodeNumber, OpenFlags, SeekWhence};

/// VFS mount point.
pub struct MountPoint {
    /// The device ID.
    pub device_id: u32,
    /// The mount point path.
    pub mount_point: &'static str,
    /// The filesystem type.
    pub fs_type: &'static str,
    /// The root inode.
    pub root_inode: InodeNumber,
}

impl MountPoint {
    /// Creates a new mount point.
    pub const fn new(
        device_id: u32,
        mount_point: &'static str,
        fs_type: &'static str,
        root_inode: InodeNumber,
    ) -> Self {
        Self {
            device_id,
            mount_point,
            fs_type,
            root_inode,
        }
    }
}

/// VFS file handle.
pub struct FileHandle {
    /// The inode number.
    pub inode: InodeNumber,
    /// The file descriptor.
    pub fd: FileDescriptor,
    /// The current offset.
    pub offset: u64,
    /// The open flags.
    pub flags: OpenFlags,
    /// Whether the file is a directory.
    pub is_dir: bool,
}

impl FileHandle {
    /// Creates a new file handle.
    pub const fn new(inode: InodeNumber, fd: FileDescriptor, flags: OpenFlags) -> Self {
        Self {
            inode,
            fd,
            offset: 0,
            flags,
            is_dir: false,
        }
    }
}

/// VFS node type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VfsNodeType {
    /// File.
    File,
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

impl From<FileType> for VfsNodeType {
    fn from(ft: FileType) -> Self {
        match ft {
            FileType::Regular => VfsNodeType::File,
            FileType::Directory => VfsNodeType::Directory,
            FileType::Symlink => VfsNodeType::Symlink,
            FileType::BlockDevice => VfsNodeType::BlockDevice,
            FileType::CharacterDevice => VfsNodeType::CharacterDevice,
            FileType::Fifo => VfsNodeType::Fifo,
            FileType::Socket => VfsNodeType::Socket,
        }
    }
}

/// VFS operations trait.
pub trait VfsOps {
    /// Opens a file.
    fn open(&self, path: &str, flags: OpenFlags) -> Result<FileHandle, ()>;

    /// Closes a file.
    fn close(&self, fd: FileDescriptor) -> Result<(), ()>;

    /// Reads data from a file.
    fn read(&self, fd: FileDescriptor, offset: u64, buffer: &mut [u8]) -> Result<usize, ()>;

    /// Writes data to a file.
    fn write(&self, fd: FileDescriptor, offset: u64, buffer: &[u8]) -> Result<usize, ()>;

    /// Seeks to a position in a file.
    fn seek(&self, fd: FileDescriptor, offset: i64, whence: SeekWhence) -> Result<u64, ()>;

    /// Gets file metadata.
    fn stat(&self, path: &str) -> Result<FileMetadata, ()>;

    /// Creates a directory.
    fn mkdir(&self, path: &str) -> Result<(), ()>;

    /// Removes a file.
    fn unlink(&self, path: &str) -> Result<(), ()>;

    /// Lists directory entries.
    fn readdir(&self, path: &str) -> Result<Vec<&'static str>, ()>;
}

/// VFS instance.
pub struct Vfs {
    /// The mount points.
    pub mounts: Vec<MountPoint>,
    /// The open file handles.
    pub files: Vec<Option<FileHandle>>,
    /// The next file descriptor to allocate.
    pub next_fd: u32,
}

impl Vfs {
    /// Creates a new VFS instance.
    pub const fn new() -> Self {
        Self {
            mounts: Vec::new(),
            files: Vec::new(),
            next_fd: 3,
        }
    }

    /// Mounts a filesystem.
    pub fn mount(&mut self, mount: MountPoint) {
        log::info!("Mounting {} at {}", mount.fs_type, mount.mount_point);
        self.mounts.push(mount);
    }

    /// Opens a file.
    pub fn open(&mut self, path: &str, flags: OpenFlags) -> Result<FileDescriptor, ()> {
        log::debug!("VFS open: {}", path);

        let fd = FileDescriptor::new(self.next_fd);
        self.next_fd += 1;

        let handle = FileHandle::new(InodeNumber::new(0), fd, flags);
        self.files.push(Some(handle));

        Ok(fd)
    }

    /// Closes a file.
    pub fn close(&mut self, fd: FileDescriptor) -> Result<(), ()> {
        log::debug!("VFS close: fd {}", fd.as_u32());
        if let Some(pos) = self.files.iter().position(|f| f.as_ref().map(|f| f.fd == fd).unwrap_or(false)) {
            self.files.remove(pos);
            Ok(())
        } else {
            Err(())
        }
    }

    /// Reads data from a file.
    pub fn read(&self, fd: FileDescriptor, offset: u64, buffer: &mut [u8]) -> Result<usize, ()> {
        log::debug!("VFS read: fd {}, offset {}, len {}", fd.as_u32(), offset, buffer.len());
        Err(())
    }

    /// Writes data to a file.
    pub fn write(&self, fd: FileDescriptor, offset: u64, buffer: &[u8]) -> Result<usize, ()> {
        log::debug!("VFS write: fd {}, offset {}, len {}", fd.as_u32(), offset, buffer.len());
        Err(())
    }

    /// Seeks to a position in a file.
    pub fn seek(&self, fd: FileDescriptor, offset: i64, whence: SeekWhence) -> Result<u64, ()> {
        log::debug!("VFS seek: fd {}, offset {}, whence {:?}", fd.as_u32(), offset, whence);
        Ok(0)
    }

    /// Gets file metadata.
    pub fn stat(&self, path: &str) -> Result<FileMetadata, ()> {
        log::debug!("VFS stat: {}", path);
        Err(())
    }

    /// Creates a directory.
    pub fn mkdir(&self, path: &str) -> Result<(), ()> {
        log::debug!("VFS mkdir: {}", path);
        Ok(())
    }

    /// Removes a file.
    pub fn unlink(&self, path: &str) -> Result<(), ()> {
        log::debug!("VFS unlink: {}", path);
        Ok(())
    }

    /// Lists directory entries.
    pub fn readdir(&self, path: &str) -> Result<Vec<&'static str>, ()> {
        log::debug!("VFS readdir: {}", path);
        Ok(Vec::new())
    }
}

impl Default for Vfs {
    fn default() -> Self {
        Self::new()
    }
}

/// The global VFS instance.
static mut VFS_INSTANCE: Vfs = Vfs::new();

/// Initializes the VFS.
pub fn init() {
    log::info!("VFS initialized");
}

/// Mounts a filesystem.
pub fn mount(device_id: u32, mount_point: &'static str, fs_type: &'static str) -> Result<(), ()> {
    unsafe {
        let mount = MountPoint::new(device_id, mount_point, fs_type, InodeNumber::new(1));
        VFS_INSTANCE.mount(mount);
    }
    Ok(())
}

/// Opens a file.
pub fn open(path: &str, flags: OpenFlags) -> Result<FileDescriptor, ()> {
    unsafe {
        VFS_INSTANCE.open(path, flags)
    }
}

/// Closes a file.
pub fn close(fd: FileDescriptor) -> Result<(), ()> {
    unsafe {
        VFS_INSTANCE.close(fd)
    }
}

/// Reads data from a file.
pub fn read(fd: FileDescriptor, offset: u64, buffer: &mut [u8]) -> Result<usize, ()> {
    unsafe {
        VFS_INSTANCE.read(fd, offset, buffer)
    }
}

/// Writes data to a file.
pub fn write(fd: FileDescriptor, offset: u64, buffer: &[u8]) -> Result<usize, ()> {
    unsafe {
        VFS_INSTANCE.write(fd, offset, buffer)
    }
}

/// Seeks to a position in a file.
pub fn seek(fd: FileDescriptor, offset: i64, whence: SeekWhence) -> Result<u64, ()> {
    unsafe {
        VFS_INSTANCE.seek(fd, offset, whence)
    }
}

/// Gets file metadata.
pub fn stat(path: &str) -> Result<FileMetadata, ()> {
    unsafe {
        VFS_INSTANCE.stat(path)
    }
}
