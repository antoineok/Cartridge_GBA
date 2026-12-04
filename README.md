# Cartridge

Cartridge is a command-line SDK written in Rust for inspecting and generating Game Boy Advance (GBA) ROM headers, building a ROM through a project's Makefile, and launching an emulator.

This README documents **only the functionality currently implemented**.

## Requirements

- Rust and Cargo, to build the SDK.
- `make`, for `cartridge build`.
- An ARM toolchain such as `arm-none-eabi-gcc` and `arm-none-eabi-objcopy`, for the included assembly-based bootstrap test.
- A GBA emulator such as `ayydbg`, for `cartridge emu`.

The SDK itself runs on the host computer. The external build tools and emulator must be installed separately for their respective commands.

## Build the SDK

From the repository root:

```sh
cargo build
cargo test
```

During development, the commands below can be invoked with `cargo run --` in place of `cartridge`.

## Commands

```text
cartridge hdr dump <FILE>
cartridge hdr gen [OPTIONS]
cartridge build [PATH]
cartridge emu [OPTIONS]
```

Use `cartridge --help` for the top-level command list.

### Inspect a ROM header

```sh
cartridge hdr dump game.gba
```

`hdr dump` reads one ROM and displays header information, including the entry-point instruction and decoded destination, Nintendo logo checks, title, game and maker codes, reserved fields, software version, and complement checksum.

### Generate a ROM header

```sh
cartridge hdr gen --binary program.bin --output program.gba --name "MY GAME"
```

The command writes a GBA cartridge header followed by the **unchanged input binary**.

| Option | Description |
| --- | --- |
| `-b, --binary FILE` | Input binary (required) |
| `-o, --output FILE` | Output ROM (required) |
| `-n, --name TEXT` | Internal game title, up to 12 ASCII characters; defaults to the output filename stem, truncated to 12 characters |
| `-e, --entrypoint N` | ROM-relative entry-point offset, decimal or hexadecimal (`0x`); defaults to `0xC0` |
| `--game-code TEXT` | Four-character ASCII game code; defaults to `ABCE` |
| `--maker-code TEXT` | Two-character ASCII maker code; defaults to `00` |
| `--version N` | Software version, from 0 to 255; defaults to `0` |
| `-h, --help` | Display command help |

The generator computes the header checksum and uses a temporary output file before publishing the finished ROM. It also rejects input and output paths that resolve to the same file. A valid header **does not by itself make an arbitrary binary executable on the GBA**.

### Build a project

```sh
cartridge build
cartridge build ./test
```

`build` invokes `make` in the current directory, or in the supplied optional project directory. The project's **Makefile** defines the compilation and ROM-generation steps; the SDK does not compile ARM source code on its own.

### Launch an emulator

```sh
cartridge emu
cartridge emu --rom test/test.gba
cartridge emu --emulator /path/to/ayydbg --rom test/test.gba
```

| Option | Description |
| --- | --- |
| `-r, --rom FILE` | ROM to launch; defaults to `test.gba` |
| `-e, --emulator FILE` | Emulator executable; defaults to `ayydbg` |
| `-h, --help` | Display command help |

The SDK starts the emulator with `--rom FILE` and waits for it to exit. If not given an explicit executable path, `ayydbg` must be available through the system's executable search path.

## Bootstrap test

The current test project uses a handwritten ARM assembly bootstrap (`bootstrap.S`), a GBA linker script (`gba.ld`), and a Makefile. Its build process is:

```text
bootstrap.S + gba.ld
        |
        v
      test.elf
        |
 arm-none-eabi-objcopy
        |
        v
      test.bin
        |
  cartridge hdr gen
        |
        v
      test.gba
```

The bootstrap configures GBA video mode 3 and fills the 240 × 160 framebuffer with red. The provided bootstrap is an initial demonstration, not a fully initialized runtime.

If the test Makefile is in `test/`, run:

```sh
cargo run -- build test
cargo run -- emu --rom test/test.gba
```

## AI assistance

AI tools have been used for **technical explanations, code review, and documentation generation**, including drafting this README. Their role is to help clarify concepts, review implementations, and identify potential errors.

The project author remains responsible for development decisions, reviewing and validating documentation, and testing the project. Any AI-generated code snippets incorporated into the repository should be disclosed accurately where applicable.
