# LunarOS API Reference

## Overview

This document provides a comprehensive reference for the LunarOS public API. The API is organized by subsystem and follows consistent naming conventions and design patterns.

## Kernel API

### Process Management

```rust
/// Creates a new process.
pub fn create_process(name: &str, flags: ProcessFlags) -> Result<Pid, KernelError>;

/// Terminates a process.
pub fn terminate_process(pid: Pid, exit_code: i32) -> Result<(), KernelError>;

/// Waits for a process to exit.
pub fn waitpid(pid: Pid) -> Result<i32, KernelError>;
```

### Thread Management

```rust
/// Creates a new thread.
pub fn create_thread(name: &str, flags: ThreadFlags) -> Result<Tid, KernelError>;

/// Joins a thread.
pub fn join_thread(tid: Tid) -> Result<(), KernelError>;
```

### Scheduling

```rust
/// Yields the current task's time slice.
pub fn yield_task() -> Result<(), KernelError>;

/// Sets the priority of the current task.
pub fn set_priority(priority: Priority) -> Result<(), KernelError>;
```

### System Calls

```rust
/// Reads from a file descriptor.
pub fn read(fd: i32, buf: &mut [u8]) -> Result<usize, KernelError>;

/// Writes to a file descriptor.
pub fn write(fd: i32, buf: &[u8]) -> Result<usize, KernelError>;

/// Opens a file.
pub fn open(path: &str, flags: OpenFlags) -> Result<i32, KernelError>;

/// Closes a file descriptor.
pub fn close(fd: i32) -> Result<(), KernelError>;

/// Maps memory into the address space.
pub fn mmap(addr: usize, length: usize, prot: Protection, flags: MapFlags) -> Result<*mut u8, KernelError>;

/// Unmaps memory from the address space.
pub fn munmap(addr: *mut u8, length: usize) -> Result<(), KernelError>;
```

### IPC

```rust
/// Creates an IPC port.
pub fn create_port(name: &str) -> Result<PortId, KernelError>;

/// Sends a message to a port.
pub fn send(port: PortId, message: IpcMessage) -> Result<(), KernelError>;

/// Receives a message from a port.
pub fn receive(port: PortId) -> Result<IpcMessage, KernelError>;
```

### Memory Management

```rust
/// Allocates a physical frame.
pub fn alloc_frame() -> Result<PhysFrame, KernelError>;

/// Frees a physical frame.
pub fn free_frame(frame: PhysFrame) -> Result<(), KernelError>;

/// Maps a virtual page to a physical frame.
pub fn map_page(virt: VirtPage, phys: PhysFrame, flags: PageFlags) -> Result<(), KernelError>;

/// Unmaps a virtual page.
pub fn unmap_page(virt: VirtPage) -> Result<(), KernelError>;
```

## Filesystem API

### File Operations

```rust
/// Opens a file.
pub fn open(path: &str) -> Result<InodeNumber, KernelError>;

/// Reads data from a file.
pub fn read(inode: InodeNumber, offset: u64, buffer: &mut [u8]) -> Result<usize, KernelError>;

/// Writes data to a file.
pub fn write(inode: InodeNumber, offset: u64, buffer: &[u8]) -> Result<usize, KernelError>;

/// Closes a file.
pub fn close(inode: InodeNumber) -> Result<(), KernelError>;

/// Gets file metadata.
pub fn stat(inode: InodeNumber) -> Result<FileMetadata, KernelError>;
```

### Directory Operations

```rust
/// Creates a directory.
pub fn mkdir(path: &str) -> Result<(), KernelError>;

/// Removes a directory.
pub fn rmdir(path: &str) -> Result<(), KernelError>;

/// Reads directory entries.
pub fn readdir(dir: InodeNumber) -> Result<Vec<DirEntry>, KernelError>;
```

## Graphics API

### Rendering

```rust
/// Clears the framebuffer with a color.
pub fn clear(color: Color) -> Result<(), KernelError>;

/// Draws a filled rectangle.
pub fn fill_rect(rect: &Rect, color: Color) -> Result<(), KernelError>;

/// Draws a pixel.
pub fn draw_pixel(x: u32, y: u32, color: Color) -> Result<(), KernelError>;

/// Draws a line.
pub fn draw_line(x1: u32, y1: u32, x2: u32, y2: u32, color: Color) -> Result<(), KernelError>;
```

### Window Management

```rust
/// Creates a new window.
pub fn create_window(title: &str, x: u32, y: u32, width: u32, height: u32, flags: WindowFlags) -> Result<WindowId, KernelError>;

/// Destroys a window.
pub fn destroy_window(id: WindowId) -> Result<(), KernelError>;

/// Brings a window to the front.
pub fn bring_to_front(id: WindowId) -> Result<(), KernelError>;
```

## UI API

### Widgets

```rust
/// Creates a button widget.
pub fn create_button(label: &str) -> Result<WidgetId, KernelError>;

/// Creates a label widget.
pub fn create_label(text: &str) -> Result<WidgetId, KernelError>;

/// Creates a text field widget.
pub fn create_text_field(max_length: usize) -> Result<WidgetId, KernelError>;
```

### Layout

```rust
/// Creates a horizontal layout container.
pub fn hbox() -> Result<WidgetId, KernelError>;

/// Creates a vertical layout container.
pub fn vbox() -> Result<WidgetId, KernelError>;
```

## Networking API

### Sockets

```rust
/// Creates a socket.
pub fn socket(domain: u32, socket_type: u32, protocol: u32) -> Result<SocketId, KernelError>;

/// Binds a socket to an address.
pub fn bind(socket: SocketId, addr: &SocketAddr) -> Result<(), KernelError>;

/// Listens for connections on a socket.
pub fn listen(socket: SocketId, backlog: i32) -> Result<(), KernelError>;

/// Accepts a connection on a socket.
pub fn accept(socket: SocketId) -> Result<SocketId, KernelError>;

/// Connects a socket to an address.
pub fn connect(socket: SocketId, addr: &SocketAddr) -> Result<(), KernelError>;

/// Sends data on a socket.
pub fn send(socket: SocketId, buf: &[u8]) -> Result<usize, KernelError>;

/// Receives data on a socket.
pub fn recv(socket: SocketId, buf: &mut [u8]) -> Result<usize, KernelError>;

/// Closes a socket.
pub fn close_socket(socket: SocketId) -> Result<(), KernelError>;
```

## Security API

### Capabilities

```rust
/// Checks if the current process has a capability.
pub fn has_capability(cap: CapabilityId) -> bool;

/// Drops a capability from the current process.
pub fn drop_capability(cap: CapabilityId) -> Result<(), KernelError>;
```

### Sandboxing

```rust
/// Creates a sandboxed process.
pub fn sandbox(pid: Pid, capabilities: u64) -> Result<(), KernelError>;
```

## Package Manager API

### Package Operations

```rust
/// Installs a package.
pub fn install(package: &str) -> Result<(), KernelError>;

/// Removes a package.
pub fn remove(package: &str) -> Result<(), KernelError>;

/// Upgrades a package.
pub fn upgrade(package: &str) -> Result<(), KernelError>;

/// Lists installed packages.
pub fn list_packages() -> Result<Vec<PackageInfo>, KernelError>;
```

## Configuration API

### Settings

```rust
/// Gets a configuration value.
pub fn get(key: &str) -> Option<ConfigValue>;

/// Sets a configuration value.
pub fn set(key: &str, value: ConfigValue) -> Result<(), KernelError>;
```

## Time API

### Clock

```rust
/// Returns the current timestamp.
pub fn now() -> Timestamp;

/// Sleeps for the given duration.
pub fn sleep(duration: Duration) -> Result<(), KernelError>;
```