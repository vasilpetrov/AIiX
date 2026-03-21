# Rust Microkernel OS for AArch64

A modern microkernel operating system written in Rust targeting ARM64 architecture.

## Architecture Overview

- **Microkernel Design**: Minimal kernel with drivers in userspace (inspired by Redox OS)
- **ARM64 Target**: Bare-metal AArch64 with 4-level page tables
- **Memory Safety**: Leverages Rust's ownership and borrowing system
- **Capability-based Security**: Fine-grained resource access control

## Project Structure

```
os/
├── kernel/           # Microkernel core
│   ├── src/
│   │   ├── arch/    # ARM64-specific code
│   │   ├── mm/      # Memory management
│   │   ├── proc/    # Process management
│   │   ├── ipc/     # Inter-process communication
│   │   └── sync/    # Synchronization primitives
├── drivers/         # User-space drivers
│   ├── uart/        # Serial console driver
│   └── virtio/      # VirtIO device drivers
├── libs/            # System libraries
│   ├── libc/        # C library compatibility
│   └── libos/       # OS-specific libraries
├── userspace/       # User applications
│   ├── init/        # Initialization process
│   └── shell/       # Command shell
└── tools/          # Build and development tools
```

## Features Implemented

### Phase 1: Foundation
- [x] ARM64 boot sequence with assembly startup
- [x] Higher-half kernel memory layout
- [x] Basic UART serial output
- [x] Memory management framework
  - Buddy system physical allocator
  - Linked-list first-fit heap allocator
  - 4-level page table structure
- [x] Process management
  - Process table with PID allocation
  - Context switching support
  - Priority-based scheduler
- [x] Inter-Process Communication (IPC)
  - Message passing channels
  - Capability-based security
  - Synchronous/async communication
- [x] Synchronization primitives
  - Spin locks
  - Once initialization

### Phase 2: Core Services (Planned)
- [ ] Complete MMU implementation
- [ ] Exception and interrupt handling
- [ ] Device driver framework
- [ ] Filesystem abstraction
- [ ] Network stack

### Phase 3: Hardware Support (Planned)
- [ ] UART, timer, interrupt controller drivers
- [ ] VirtIO block and network devices
- [ ] Graphics framebuffer support
- [ ] Input device drivers

### Phase 4: Userland & Applications (Planned)
- [ ] Standard C library (libc)
- [ ] Shell and basic utilities
- [ ] Package management
- [ ] Development tools

## Building

### Prerequisites
- Rust nightly toolchain
- `aarch64-unknown-none` target
- QEMU for emulation

### Setup
```bash
# Add ARM64 target
rustup target add aarch64-unknown-none

# Build the kernel
cargo build --target aarch64-unknown-none --release

# Run in QEMU
make run
```

### Using Makefile
```bash
make build    # Build kernel
make run      # Run in QEMU
make debug    # Run with GDB stub
make clean    # Clean build artifacts
```

## Testing

The project includes:
- Unit tests with mock hardware interfaces
- Integration tests in QEMU emulator
- Kernel panic handler with register dump
- Structured logging system

## Design Principles

1. **Safety First**: Isolate unsafe code to hardware abstraction layer
2. **Minimal Kernel**: Move drivers to userspace where possible
3. **Explicit Capabilities**: No implicit resource access
4. **Zero-cost Abstractions**: Minimal runtime overhead
5. **Formal Verification**: Critical components verified where possible

## Documentation

- `plan.md`: Detailed development roadmap
- Architecture documentation in Rustdoc
- API reference for kernel interfaces
- Developer guide for contributing

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Redox OS for microkernel design inspiration
- Rust Embedded Working Group for hardware abstraction patterns
- ARM Trusted Firmware for boot process reference