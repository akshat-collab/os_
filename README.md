# SimpleOS - A Cross-Platform Operating System

A modern, cross-platform advanced operating system project built from scratch with advanced features including GUI capabilities, multi-level process management, sophisticated memory management, and more.

## Features (Implemented)
- Cross-platform development (Mac/Windows/Linux)
- Modern GUI with hardware acceleration
- Dynamic memory management and NUMA support
- Multilevel Feedback Queue Process scheduling
- Virtual memory and paging
- Advanced security subsystem with memory protection
- Cooperative multitasking with process control blocks
- Comprehensive file system design
- Network stack with TCP/IP support
- Device drivers and hardware abstraction
- Interactive shell and user interface

## Architecture
```
SimpleOS/
├── kernel/          # Core kernel components
├── drivers/         # Hardware drivers
├── gui/            # GUI system and window manager
├── userspace/      # User applications and shell
├── filesystem/     # File system implementation
├── network/        # Network stack
├── build/          # Build system and toolchain
├── bootloader/     # Boot sequence
├── emulator/       # QEMU/VM integration
└── tools/          # Development tools
```

## Build Requirements
- Rust (for safe systems programming)
- NASM (for assembly)
- QEMU (for testing)
- Cross-compilation toolchain

## Quick Start
```bash
# Install dependencies
make setup

# Build the OS
make build

# Run in emulator
make run

# Create bootable image
make image
```

## Development
This OS is designed to be:
- Memory safe (using Rust)
- Modular and extensible
- Well-documented
- Beginner-friendly for OS development learning

## License
MIT License - See LICENSE file for details
