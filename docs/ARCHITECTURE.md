# Architecture

This document is a map of the codebase and the `.moss` on-disk format (version 2). It is meant to get a new contributor from "I cloned the repo" to "I know where my change goes" in a few minutes.

## Module map

| Path | Size (approx.) | Responsibility | Difficulty to change |
|---|---|---|---|
| `src/storage.rs` | ~950 lines | Archive engine: header/index read & write, entry index, checkpoints, compaction, path normalization, timestamps | Medium — most tests live here, format is versioned |
| `src/main.rs` | ~150 lines | CLI parsing (`create`, `attach`, `clean`, `inspect`, `mount-helper`), usage text, dispatch | Easy |
| `src/tui.rs` | ~1,650 lines | Interactive dashboard: storage list, file browser, preview, mount/unmount UI, config persistence | Easy–medium (UI code, lots of state) |
| `src/fuse_driver.rs` | ~1,460 lines | Linux/Android FUSE filesystem (`fuser`) built on `SharedMoss` | Hard — OS semantics, needs Linux to run |
| `src/windows_driver.rs` | ~1,270 lines | Windows Dokan filesystem built on `SharedMoss` | Hard — OS semantics, needs Dokan + Windows to run |
| `src/lib.rs` | 9 lines | Module exports, target-gated driver modules | — |
| `build.rs` | ~15 lines | Increments a build stamp in `OUT_DIR` and exposes `BUILD_NUMBER` to the TUI footer | — |

`storage::SharedMoss` is `Arc<Mutex<Moss>>`: both drivers and the TUI hold a handle to the same archive and serialize mutations through the mutex.

## `.moss` file format (version 2)

All integers are little-endian. Offsets are absolute byte positions from the start of the file.

```
offset 0                                                              EOF
┌────────────────┬───────────────────────────┬──────────────────────────┐
│ header (64 B)  │ payload region (append)   │ index record (appended)  │
└────────────────┴───────────────────────────┴──────────────────────────┘
```

### Header (64 bytes)

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | Magic: ASCII `MOSS` |
| 4 | 2 | Format version (`u16`): `2` is current, `1` is legacy |
| 6 | 8 | `index_pointer` (`u64`): byte offset of the active index record |
| 14 | 50 | Reserved, zero-filled |

### Payload region

File contents are appended at the current end of the file (`seek(End(0))` then `write_all`). Nothing in this region is ever overwritten or edited. A handle is stored in the index as `(start_byte, block_length)`. Overwriting a file appends a new payload and points the index at it; deleting only removes the index entry. That is why deletes/overwrites grow the file and why `clean` exists.

### Index record

Starts at `index_pointer`:

| Field | Type | Notes |
|---|---|---|
| Magic | 4 bytes | ASCII `MOSI` |
| `entry_count` | `u64` | Capped at `MAX_ENTRY_COUNT` (10,000,000) on load |
| Entries | repeated `entry_count` times | Sorted by path (stored in a `BTreeMap`) |

Each entry:

| Field | Type | Notes |
|---|---|---|
| `path_length` | `u32` | Must be non-zero and ≤ 1 MiB |
| `path` | UTF-8 bytes | Normalized virtual path (forward slashes, no `..`) |
| `kind` | `u8` | `0` = file, `1` = directory, `2` = symlink |
| `start_byte` | `u64` | Payload offset (0 for directories) |
| `block_length` | `u64` | Payload length in bytes |
| `mode` | `u16` | POSIX-style permission bits |
| `uid` | `u32` | |
| `gid` | `u32` | |
| `atime` | `i64` seconds + `u32` nanoseconds | |
| `mtime` | `i64` seconds + `u32` nanoseconds | |
| `ctime` | `i64` seconds + `u32` nanoseconds | |

On load, every non-directory entry is validated so `start_byte + block_length <= index_pointer` (no overflow, no overlap with the active index), and duplicate paths are rejected.

### Checkpointing

The index is an append-only log too: writing a checkpoint (`flush_index`) serializes the whole index and appends it at EOF, then rewrites the header's `index_pointer` (offset 6) to point at the new record. `sync_data` is called after the index write and again after the header update, so a crash leaves either the previous or the new index valid — never a mix.

Checkpoints happen when:

- the caller invokes `Moss::sync()` / `Moss::checkpoint()`;
- 4,096 mutations have accumulated, or 5 seconds have passed since the last checkpoint (`mark_index_dirty`);
- the archive has been idle for a while — the FUSE driver starts an `IdleCheckpoint` background thread (30 s idle delay), and the Windows driver checkpoints from its own loop after 10 s idle;
- `compact()` runs.

### Compaction (`moss clean`)

`Moss::compact()`:

1. Checkpoints the current index.
2. Creates a temp file next to the archive (`<name>.tmp`, via `Path::with_extension("tmp")`).
3. Copies only live payloads, writing a fresh payload region, and assigns them new offsets.
4. Writes a fresh index and header into the temp file, syncs it.
5. Atomically renames the temp file over the original path and reopens it.

This drops unlinked (deleted/overwritten) payloads and all old index records.

### Legacy version 1

Version 1 archives end with a single index (no `MOSI` header): repeated records of `path_length: u16`, path bytes, `start_byte: u64`, `block_length: u64`, `next_chunk: u64`, running to EOF. `open()` accepts them, converts entries to the v2 model, and immediately re-flushes them as a v2 index (`load_legacy_index`). New code must keep reading v1 archives.

## Testing strategy

- `tests/compact_test.rs` covers write → delete → `compact()` → reopen and verifies payloads survive with reclaimed space. It uses `std::env::temp_dir()` so it runs on Linux and Windows CI.
- `storage.rs` is deliberately independent of the OS drivers, so most engine behavior can be tested in `cargo test` without mounting anything.
- The drivers are not covered by CI (they need FUSE/Dokan at runtime); PRs touching them should include manual test notes.

## Ideas for where to start

- Adding a CLI subcommand? `src/main.rs` is small; the engine API is `Moss::{create, open, entries, get_entry, read_file, write_file, remove_prefix, rename_prefix, compact, sync}`.
- Working on the engine? Read `create`, `open`, `load_index`, `flush_index`, `compact` in `src/storage.rs` in that order.
- Improving the TUI? Everything lives in `src/tui.rs`; state is held in the app struct and rendered with ratatui widgets.

See [GOOD_FIRST_ISSUES.md](GOOD_FIRST_ISSUES.md) for concrete tasks.
