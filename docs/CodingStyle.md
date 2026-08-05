# LunarOS Coding Style

## General Principles

1. **No `unsafe` unless justified** — Every `unsafe` block must be documented with the specific safety invariant it maintains.
2. **100% rustfmt** — All code must be formatted with `rustfmt`.
3. **Strict clippy** — All code must pass `cargo clippy` with warnings treated as errors.
4. **Extensive documentation** — All public APIs must have documentation comments.
5. **Examples everywhere** — Every crate must include examples.
6. **Large comments explaining architecture** — Architecture decisions must be documented.
7. **No magic numbers** — All constants must have meaningful names.
8. **No spaghetti code** — Code must be well-organized and modular.
9. **SOLID where applicable** — Follow SOLID principles for object-oriented design.
10. **Prefer composition** — Favor composition over inheritance.

## Naming Conventions

### Crate Names

- Use `kebab-case` (e.g., `lunar-kernel`, `lunar-memory`)
- Prefix with `lunar-` for all LunarOS crates
- Use descriptive names that indicate the crate's purpose

### Module Names

- Use `snake_case` (e.g., `scheduler`, `memory_manager`)
- Use short, descriptive names

### Function Names

- Use `snake_case` (e.g., `create_process`, `alloc_frame`)
- Use verbs for actions (e.g., `read`, `write`, `allocate`, `free`)

### Type Names

- Use `PascalCase` (e.g., `ProcessId`, `MemoryRegion`, `Scheduler`)
- Use nouns for types (e.g., `Allocator`, `Manager`, `Driver`)

### Constant Names

- Use `SCREAMING_SNAKE_CASE` (e.g., `MAX_SYSCALLS`, `PAGE_SIZE`)
- Use descriptive names that indicate the value's purpose

### Trait Names

- Use `PascalCase` with a `-able` or `-or` suffix where appropriate
- Use nouns for traits (e.g., `BlockDevice`, `GpuDriver`)

### Enum Variant Names

- Use `PascalCase` (e.g., `RealTime`, `Normal`, `Idle`)
- Use descriptive names that indicate the variant's purpose

### Struct Field Names

- Use `snake_case` (e.g., `process_id`, `memory_size`)
- Use descriptive names

## File Organization

### Crate Structure

```
crates/lunar-<name>/
├── Cargo.toml
├── README.md
├── src/
│   └── lib.rs
├── tests/
│   └── mod.rs
├── examples/
│   └── basic.rs
└── benches/
    └── mod.rs
```

### Module Structure

```rust
// src/lib.rs
//! Crate-level documentation

pub mod module1;
pub mod module2;

// src/module1.rs
//! Module-level documentation

pub struct Type1;
pub fn function1() {}
```

## Documentation Standards

### Crate-Level Documentation

Every crate must have:
- A description of what the crate does
- An architecture overview
- A safety section documenting unsafe operations
- A usage example

### Module-Level Documentation

Every module must have:
- A description of what the module provides
- A design section explaining the implementation
- A list of public types and functions

### Function Documentation

Every public function must have:
- A description of what the function does
- Parameter descriptions
- Return value description
- Safety notes if the function uses `unsafe`
- Example usage

### Type Documentation

Every public type must have:
- A description of what the type represents
- Field descriptions for structs
- Variant descriptions for enums

## Error Handling

- Use `Result<T, E>` for fallible operations
- Define custom error types for each crate
- Use `?` operator for error propagation
- Never use `unwrap()` in production code
- Use `expect()` with descriptive messages when unwrapping is necessary

## Testing

- Every crate must have unit tests
- Integration tests for cross-crate functionality
- Kernel tests for kernel-level code
- Stress tests for performance-critical paths
- Memory leak tests for allocation-heavy code
- Performance benchmarks for critical paths

## CI/CD

- All code must pass CI checks before merging
- CI runs on every push and pull request
- CI includes formatting, linting, testing, and documentation checks