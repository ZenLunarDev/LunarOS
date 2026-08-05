//! Synchronization primitives for LunarOS.
//!
//! This crate provides synchronization primitives for kernel
//! and userspace code. It includes mutexes, semaphores,
//! read-write locks, and spinlocks.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

/// A spinlock-based mutex.
pub struct SpinLock<T> {
    /// The locked state.
    locked: bool,
    /// The protected data.
    data: T,
}

impl<T> SpinLock<T> {
    /// Creates a new spinlock with the given data.
    pub const fn new(data: T) -> Self {
        Self {
            locked: false,
            data,
        }
    }

    /// Acquires the lock.
    #[allow(clippy::while_immutable_condition)]
    pub fn lock(&mut self) -> &mut T {
        while self.locked {
            core::hint::spin_loop();
        }
        self.locked = true;
        &mut self.data
    }

    /// Releases the lock.
    pub fn unlock(&mut self) {
        self.locked = false;
    }
}

/// A semaphore.
pub struct Semaphore {
    /// The current count.
    count: usize,
}

impl Semaphore {
    /// Creates a new semaphore with the given initial count.
    pub const fn new(count: usize) -> Self {
        Self { count }
    }

    /// Waits (decrements) the semaphore.
    #[allow(clippy::while_immutable_condition)]
    pub fn wait(&mut self) {
        while self.count == 0 {
            core::hint::spin_loop();
        }
        self.count -= 1;
    }

    /// Signals (increments) the semaphore.
    pub fn signal(&mut self) {
        self.count += 1;
    }
}

/// A read-write lock.
pub struct RwLock<T> {
    /// The reader count.
    readers: usize,
    /// The writer flag.
    writer: bool,
    /// The protected data.
    data: T,
}

impl<T> RwLock<T> {
    /// Creates a new read-write lock with the given data.
    pub const fn new(data: T) -> Self {
        Self {
            readers: 0,
            writer: false,
            data,
        }
    }

    /// Acquires a read lock.
    #[allow(clippy::while_immutable_condition)]
    pub fn read(&mut self) -> &T {
        while self.writer {
            core::hint::spin_loop();
        }
        self.readers += 1;
        &self.data
    }

    /// Releases a read lock.
    pub fn read_unlock(&mut self) {
        self.readers -= 1;
    }

    /// Acquires a write lock.
    #[allow(clippy::while_immutable_condition)]
    pub fn write(&mut self) -> &mut T {
        while self.writer || self.readers > 0 {
            core::hint::spin_loop();
        }
        self.writer = true;
        &mut self.data
    }

    /// Releases a write lock.
    pub fn write_unlock(&mut self) {
        self.writer = false;
    }
}

/// Initializes the synchronization subsystem.
pub fn init() {
    log::info!("Synchronization subsystem initialized");
}