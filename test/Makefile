
# Day 3 — GBA red-screen bootstrap

ARM_GCC  ?= arm-none-eabi-gcc
OBJCOPY  ?= arm-none-eabi-objcopy
SDK      ?= ../target/debug/cartridge

.PHONY: all
all: test.gba

# Assemble and link the ARM bootstrap.
test.elf: bootstrap.S gba.ld
	$(ARM_GCC) -mcpu=arm7tdmi -marm -mlittle-endian -nostdlib -T gba.ld -o $@ bootstrap.S

# Extract the raw executable.
test.bin: test.elf
	$(OBJCOPY) -O binary $< $@

# Generate the GBA cartridge.
test.gba: test.bin
	$(SDK) hdr gen --binary $< --output $@ --name REDSCREEN
