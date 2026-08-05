# LunarOS Contributor Guide

## Getting Started

### Prerequisites

- Rust 1.97+ (latest stable)
- Git
- QEMU (for testing)
- A Unix-like environment (Linux, macOS, or WSL on Windows)

### Building the Project

```bash
# Clone the repository
git clone https://github.com/ZenLunarDev/LunarOS.git
cd LunarOS

# Build the kernel
cargo build -p lunar-kernel

# Run in QEMU
cargo run -p lunar-kernel --target x86_64-unknown-none
```

### Running Tests

```bash
# Run all tests
cargo test --all

# Run tests for a specific crate
cargo test -p lunar-kernel

# Run kernel tests
cargo test -p lunar-kernel --target x86_64-unknown-none
```

### Code Formatting

```bash
# Format all code
cargo fmt --all

# Check formatting
cargo fmt --all -- --check
```

### Linting

```bash
# Run clippy
cargo clippy --all-targets --all -- -D warnings
```

## Development Workflow

### Branching Model

LunarOS uses a simplified Git flow:

- `main` — Stable release branch
- `develop` — Development branch
- `feature/*` — Feature branches
- `fix/*` — Bugfix branches
- `docs/*` — Documentation branches

### Commit Guidelines

Commits should follow the conventional commits format:

```
<type>(<scope>): <subject>

<body>

<footer>
```

**Types:**
- `feat` — New feature
- `fix` — Bug fix
- `docs` — Documentation changes
- `refactor` — Code refactoring
- `test` — Test additions or changes
- `chore` — Maintenance tasks
- `ci` — CI/CD changes

### Pull Request Process

1. Create a feature branch from `develop`
2. Make your changes
3. Add or update tests
4. Update documentation
5. Run `cargo fmt --all` and `cargo clippy --all-targets --all -- -D warnings`
6. Submit a pull request to `develop`
7. Wait for review and approval
8. Merge after approval

## Code Style

See [CodingStyle.md](CodingStyle.md) for detailed coding standards.

## Documentation

- [Architecture](Architecture.md)
- [Kernel](Kernel.md)
- [Memory](Memory.md)
- [Scheduler](Scheduler.md)
- [Driver](Driver.md)
- [Filesystem](Filesystem.md)
- [Graphics](Graphics.md)
- [WindowSystem](WindowSystem.md)
- [UI](UI.md)
- [Security](Security.md)

## Getting Help

- Open an issue on GitHub
- Join our community discussions
- Review existing documentation

## License

LunarOS is licensed under the Apache-2.0 license.