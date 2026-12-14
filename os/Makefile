TARGET := riscv64gc-unknown-none-elf
ELF := target/$(TARGET)/release/os
BIN := $(ELF).bin
BOOTLOADER := ../bootloader/opensbi.bin

.DEFAULT_GOAL := build
.PHONY: user kernel build run clean

user:
	$(MAKE) -C ../user build

kernel: user
	cargo build --release

build: kernel
	rust-objcopy --binary-architecture=riscv64 $(ELF) --strip-all -O binary $(BIN)

run: build
	qemu-system-riscv64 -machine virt -m 128M -smp 1 -nographic -bios $(BOOTLOADER) -device loader,file=$(BIN),addr=0x80200000

clean:
	cargo clean
	$(MAKE) -C ../user clean
