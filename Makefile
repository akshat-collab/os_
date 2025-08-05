# SimpleOS Build System

# Configuration
ARCH = x86_64
TARGET = x86_64-unknown-none
BUILD_DIR = build
DIST_DIR = $(BUILD_DIR)/dist
ISO_DIR = $(DIST_DIR)/iso
KERNEL_DIR = kernel
BOOTLOADER_DIR = bootloader

# Tools
CARGO = cargo
QEMU = qemu-system-x86_64
GRUB_MKRESCUE = grub-mkrescue
NASM = nasm

# Flags
CARGO_FLAGS = --target $(TARGET).json
QEMU_FLAGS = -cdrom $(BUILD_DIR)/simpleos.iso -m 128M -display gtk,zoom-to-fit=on
QEMU_FLAGS_HEADLESS = -cdrom $(BUILD_DIR)/simpleos.iso -m 128M -nographic

# Default target
.PHONY: all
all: build

# Setup development environment
.PHONY: setup
setup:
	@echo "Setting up SimpleOS development environment..."
	# Install Rust if not present
	@which rustc > /dev/null || curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
	# Install required Rust components
	rustup component add rust-src
	rustup component add llvm-tools-preview
	# Install bootimage tool
	cargo install bootimage
	# Check for required tools
	@which qemu-system-x86_64 > /dev/null || echo "Please install QEMU: brew install qemu (macOS) or apt install qemu-system-x86 (Linux)"
	@which nasm > /dev/null || echo "Please install NASM: brew install nasm (macOS) or apt install nasm (Linux)"
	@echo "Setup complete!"

# Create target specification
$(TARGET).json:
	@echo "Creating target specification..."
	@echo '{' > $(TARGET).json
	@echo '  "llvm-target": "x86_64-unknown-none",' >> $(TARGET).json
	@echo '  "data-layout": "e-m:e-i64:64-f80:128-n8:16:32:64-S128",' >> $(TARGET).json
	@echo '  "arch": "x86_64",' >> $(TARGET).json
	@echo '  "target-endian": "little",' >> $(TARGET).json
	@echo '  "target-pointer-width": "64",' >> $(TARGET).json
	@echo '  "target-c-int-width": "32",' >> $(TARGET).json
	@echo '  "os": "none",' >> $(TARGET).json
	@echo '  "executables": true,' >> $(TARGET).json
	@echo '  "linker-flavor": "ld.lld",' >> $(TARGET).json
	@echo '  "linker": "rust-lld",' >> $(TARGET).json
	@echo '  "panic-strategy": "abort",' >> $(TARGET).json
	@echo '  "disable-redzone": true,' >> $(TARGET).json
	@echo '  "features": "-mmx,-sse,+soft-float",' >> $(TARGET).json
	@echo '  "code-model": "kernel"' >> $(TARGET).json
	@echo '}' >> $(TARGET).json

# Build the kernel
.PHONY: kernel
kernel: $(TARGET).json
	@echo "Building kernel..."
	cd $(KERNEL_DIR) && $(CARGO) build $(CARGO_FLAGS)

# Build the entire OS
.PHONY: build
build: kernel
	@echo "Building SimpleOS..."
	@mkdir -p $(BUILD_DIR)
	cd $(KERNEL_DIR) && $(CARGO) bootimage $(CARGO_FLAGS)
	cp $(KERNEL_DIR)/target/$(TARGET)/debug/bootimage-kernel.bin $(BUILD_DIR)/simpleos.iso

# Run in QEMU with GUI
.PHONY: run
run: build
	@echo "Starting SimpleOS in QEMU..."
	$(QEMU) $(QEMU_FLAGS)

# Run in QEMU headless (for CI/testing)
.PHONY: run-headless
run-headless: build
	@echo "Starting SimpleOS in QEMU (headless)..."
	$(QEMU) $(QEMU_FLAGS_HEADLESS)

# Run tests
.PHONY: test
test: $(TARGET).json
	@echo "Running kernel tests..."
	cd $(KERNEL_DIR) && $(CARGO) test $(CARGO_FLAGS)

# Clean build artifacts
.PHONY: clean
clean:
	@echo "Cleaning build artifacts..."
	$(CARGO) clean
	rm -rf $(BUILD_DIR)
	rm -f $(TARGET).json

# Format code
.PHONY: fmt
fmt:
	$(CARGO) fmt --all

# Check code without building
.PHONY: check
check: $(TARGET).json
	$(CARGO) check --workspace $(CARGO_FLAGS)

# Create bootable USB image
.PHONY: usb
usb: build
	@echo "Creating bootable USB image..."
	@echo "WARNING: This will overwrite the target device!"
	@read -p "Enter USB device path (e.g., /dev/sdb): " USB_DEVICE; \
	if [ -n "$$USB_DEVICE" ]; then \
		sudo dd if=$(BUILD_DIR)/simpleos.iso of=$$USB_DEVICE bs=1M status=progress; \
		sync; \
		echo "Bootable USB created successfully!"; \
	else \
		echo "No device specified, aborting."; \
	fi

# Debug with GDB
.PHONY: debug
debug: build
	@echo "Starting QEMU with GDB server..."
	$(QEMU) $(QEMU_FLAGS) -s -S &
	@echo "Connect with: gdb -ex 'target remote :1234' kernel/target/$(TARGET)/debug/kernel"

# Show help
.PHONY: help
help:
	@echo "SimpleOS Build System"
	@echo "====================="
	@echo ""
	@echo "Available targets:"
	@echo "  setup         - Setup development environment"
	@echo "  build         - Build the entire OS"
	@echo "  kernel        - Build only the kernel"
	@echo "  run           - Run OS in QEMU with GUI"
	@echo "  run-headless  - Run OS in QEMU without GUI"
	@echo "  test          - Run tests"
	@echo "  clean         - Clean build artifacts"
	@echo "  fmt           - Format code"
	@echo "  check         - Check code without building"
	@echo "  usb           - Create bootable USB image"
	@echo "  debug         - Start OS with GDB debugging"
	@echo "  help          - Show this help message"
	@echo ""
	@echo "Example usage:"
	@echo "  make setup    # First time setup"
	@echo "  make build    # Build the OS"
	@echo "  make run      # Run in emulator"
