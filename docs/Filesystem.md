# LunarOS Filesystem (LunarFS)

## Overview

LunarFS is the native filesystem for LunarOS. It is a 64-bit journaling filesystem designed for modern storage devices with support for copy-on-write, snapshots, ACLs, and SSD optimization.

## Design

### Superblock

The superblock contains filesystem metadata including:
- Magic number and version
- Block size and total block count
- Root inode number
- Journal parameters
- Feature flags

### Journaling

LunarFS uses a write-ahead journal for crash consistency. All metadata changes are first written to the journal and then committed to the main filesystem.

**Journal Modes:**
- **Writeback** — Metadata is written to journal and committed immediately
- **Ordered** — Data blocks are written before metadata is committed (default)
- **Journal** — Both data and metadata are written to the journal

### Inode Structure

Each file is represented by an inode containing:
- File type and permissions
- Owner and group IDs
- File size and timestamps
- Extent tree for data block mapping
- Extended attributes

### Extent Tree

Files use an extent tree for data block mapping. Each extent describes a contiguous range of blocks, providing efficient storage for large files.

### Directory Structure

Directories use a B+ tree for efficient lookup, insertion, and deletion of directory entries. This provides O(log n) operations even for large directories.

## Features

### 64-bit Support

LunarFS supports 64-bit addressing for large volumes and files.

### Copy-on-Write

LunarFS supports copy-on-write semantics for file modifications. When a file is modified, new blocks are allocated and the extent tree is updated to point to the new blocks.

### Snapshots (Future)

Snapshot support will allow creating point-in-time copies of the filesystem.

### Compression (Future)

Compression support will reduce storage usage for compressible data.

### Encryption Support

LunarFS supports encryption at the filesystem level with per-file encryption keys.

### ACL Support

LunarFS supports POSIX ACLs for fine-grained access control.

### SSD Optimization

LunarFS is optimized for SSD storage with:
- TRIM support
- Wear leveling
- Read-ahead caching
- Write buffering

## Performance

LunarFS is designed for high performance with:
- Fast metadata operations via B+ trees
- Efficient extent-based block mapping
- Journaling with low overhead
- SSD-optimized write patterns