# LunarOS Memory Manager

## Overview

The memory manager provides virtual and physical memory management for LunarOS. It includes a Physical Memory Manager (PMM) with buddy allocator, a Virtual Memory Manager (VMM) with page table management, a slab allocator for kernel object caching, and a page cache for file system buffering.

## Physical Memory Manager (PMM)

The PMM manages physical memory frames using a buddy allocator.

**Features:**
- Buddy allocator for efficient allocation and coalescing
- Memory region management
- Frame allocation and deallocation
- NUMA-aware allocation support

**Design:**
The buddy allocator divides memory into partitions of power-of-two sizes. When a block is freed, it is coalesced with its "buddy" if the buddy is also free. This ensures efficient memory utilization with low fragmentation.

## Virtual Memory Manager (VMM)

The VMM manages virtual address spaces using multi-level page tables.

**Features:**
- Multi-level page tables (4-level on x86_64)
- Address space creation and management
- Page mapping and unmapping
- Page fault handling
- Address space isolation

**Page Table Entry Flags:**
- Present
- Read/Write
- User/Supervisor
- Write-Through
- Cache Disable
- Accessed
- Dirty
- Huge Page
- Global
- No Execute (NX)

## Slab Allocator

The slab allocator provides caches for frequently allocated kernel objects.

**Features:**
- Object caching for reduced fragmentation
- Per-CPU caches for lockless allocation
- Object construction and destruction callbacks
- Support for arbitrary object sizes

**Common Cache Objects:**
- Task structures
- Inode objects
- File descriptor tables
- Signal handlers
- Thread control blocks

## Page Cache

The page cache caches file system pages in memory.

**Features:**
- Read-ahead caching
- Write-back buffering for dirty pages
- LRU eviction policy
- Page lock for concurrent access

## NUMA Support

The memory manager supports NUMA (Non-Uniform Memory Access) systems.

**Features:**
- Per-node memory pools
- Local allocation preference
- Memory migration support
- NUMA-aware policy API

## Address Spaces

### Physical Addresses

Physical addresses are represented as `PhysAddr` with a raw `usize` value. The memory manager ensures that all physical addresses are valid and properly aligned.

### Virtual Addresses

Virtual addresses are represented as `VirtAddr` with a raw `usize` value. The VMM manages the mapping between virtual and physical addresses.

### Memory Regions

Memory regions are represented as `PhysRange` and `VirtRange` structures that describe contiguous blocks of physical or virtual memory.