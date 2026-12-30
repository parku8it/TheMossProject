# The Moss Project

[![CI](https://github.com/parku8it/TheMossProject/actions/workflows/ci.yml/badge.svg)](https://github.com/parku8it/TheMossProject/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**A writable, mountable single-file archive — think of an ISO you can write to.**

Moss (*Mountable Organised Secure Storage; And Open Source Software!*) packs files and folders into one `.moss` file that you can mount as a drive (Windows) or directory (Linux) and use like any other disk: copy files in, edit them, organize them, then unmount and share the single file. No extraction step, no waiting for unzip.

```text
moss create backup.moss
moss attach backup.moss Z:          # Windows: mount as drive Z:
moss attach backup.moss ./mnt       # Linux:  mount at ./mnt
# ...copy files in, edit, delete, repeat...
moss clean backup.moss              # compact the archive and reclaim dead space
```

> **Status: early alpha (0.2.x).** Linux (FUSE) and Windows x86_64 (Dokan) builds work. There is no stable file-format guarantee yet, so keep backups of anything you care about.

## Features

- **Single-file storage** — one `.moss` file holds a whole tree of files and folders.
- **Mount it and use it** — Linux via FUSE, Windows via Dokan. Files are read and written through the mounted drive.
- **Writable, ISO-style workflow** — create, attach, browse with the built-in TUI (`moss inspect`), detach, share.
- **Append-only format (v2)** — writes never modify existing payload bytes, which keeps the format crash-friendly and makes deleted data recoverable in principle. Deleted or overwritten data is unlinked, not erased.
- **`clean` / compaction** — rewrites the archive with only live payloads. In practice this has reclaimed multiple GB from a single archive in seconds.
- **Two front ends** — scriptable CLI commands plus a full-screen terminal dashboard built with [ratatui](https://ratatui.rs).

## How it works

```
┌──────────────────────────── .moss file ────────────────────────────┐
│ 64-byte header │ appended file payloads … │ index (written last)   │
│ MOSS, version, │ (old versions stay here   │ MOSI, entry count,    │
│ index pointer  │  until `moss clean`)      │ path/size/mode/times  │
└────────────────────────────────────────────────────────────────────┘
```

Every write appends the payload at the end of the file, then checkpoints a new index and updates the header's pointer. Reading only follows the latest index, so an interrupted write can never corrupt existing files. Because nothing is overwritten, the file grows until you run `moss clean` (compaction). For the full layout, see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Requirements

| Platform | Mount support | Requirements |
|---|---|---|
| Linux x86_64 | FUSE | `fuse3` (`libfuse3-dev` / `fuse3-devel`), Rust via [rustup](https://rustup.rs) |
| Windows x86_64 | Dokan | [Dokan 2.x](https://github.com/dokan-dev/dokany/releases), Rust MSVC toolchain via rustup |
| Windows ARM64 | — | Not supported yet ([help wanted](docs/GOOD_FIRST_ISSUES.md)) |
| macOS / Android | — | No official support yet; `storage` + TUI compile on other platforms, mounting falls back to an error |

Moss does **not** encrypt anything yet — "Secure" refers to the crash-safe append-only design, not confidentiality. Treat `.moss` files like plain archives.

## Install

### Download a prebuilt binary

Grab the latest release from the [Releases page](https://github.com/parku8it/TheMossProject/releases/latest):

| Platform | Asset |
|---|---|
| Linux x86_64 | `moss-x86_64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 | `moss-x86_64-pc-windows-msvc.zip` |

Each archive contains the `moss` binary, `README.md`, and `LICENSE`; checksums are in `SHA256SUMS.txt` on the release page. Linux arm64 and Windows arm64 builds are not published yet.

### Build from source

```bash
git clone https://github.com/parku8it/TheMossProject.git
cd TheMossProject
cargo build --release
```

The binary is at `target/release/moss` (or `target\release\moss.exe`).

### Linux setup

```bash
# Debian / Ubuntu
sudo apt install fuse3 libfuse3-dev

# Fedora
sudo dnf install fuse3 fuse3-devel

# Arch
sudo pacman -S fuse3
```

### Windows setup

1. Install [Dokan 2.x](https://github.com/dokan-dev/dokany/releases) (the `.msi` for your architecture).
2. Install Rust with the MSVC toolchain (the [rustup](https://rustup.rs) installer sets this up), including the Visual Studio C++ build tools.

## Usage

Run `moss` with no arguments (or `moss tui`) for the interactive dashboard, `moss inspect <file.moss>` to browse an archive in the TUI, or use the CLI:

| Command | What it does |
|---|---|
| `moss create <file.moss>` | Create a new, empty archive |
| `moss attach <file.moss> <mount-point>` | Mount the archive (directory on Linux, drive letter like `Z:` on Windows) |
| `moss inspect <file.moss>` | Open the archive in the TUI |
| `moss clean <file.moss>` | Compact the archive, discarding deleted/overwritten data |
| `moss mount-helper <file.moss> <mount-point>` | Internal helper the TUI uses to mount with elevated rights |

### Examples

Linux:

```bash
./moss create notes.moss
mkdir -p ./mnt
./moss attach notes.moss ./mnt      # in another terminal
cp ~/Documents/*.md ./mnt/
ls -la ./mnt
./moss clean notes.moss             # after unmounting
```

Windows (PowerShell / cmd):

```bat
moss.exe create backup.moss
moss.exe attach backup.moss Z:
dir Z:\
```

## Roadmap

- [x] Prebuilt binaries on GitHub Releases + a release workflow
- [ ] `moss list`, `moss extract`, `moss stats` (scriptable, `--json`)
- [ ] macOS build check and mount support
- [ ] Windows ARM64 support
- [ ] Fuzzing and property tests for the archive parser
- [ ] Optional compression and encryption
- [ ] Benchmarks against zip / ISO images
- [ ] Native GUI (egui or similar)

Want to pick something up? Start with [docs/GOOD_FIRST_ISSUES.md](docs/GOOD_FIRST_ISSUES.md) and open (or claim) an issue before writing a large change.

## Contributing

Contributions of every size are welcome — code, docs, bug reports, testing on your platform, packaging, or benchmarks.

- Read [CONTRIBUTING.md](CONTRIBUTING.md) for dev setup, project layout, and review expectations.
- Browse [docs/GOOD_FIRST_ISSUES.md](docs/GOOD_FIRST_ISSUES.md) for scoped starter tasks.
- Look for the [`good first issue`](https://github.com/parku8it/TheMossProject/labels/good%20first%20issue) and [`help wanted`](https://github.com/parku8it/TheMossProject/labels/help%20wanted) labels.
- By participating you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

Licensed under the [Apache License, Version 2.0](LICENSE).


-- This README was written with AI cuz I couldn't bother with the tons of writing inconsistencies, etc.
