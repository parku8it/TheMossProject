# Good first issues — ready to file

This is a backlog of well-scoped tasks for new contributors, written so each one can be pasted directly into a GitHub issue.

**How to use this file (maintainer):** create the issues below as real GitHub issues (copy the title and body), apply the suggested labels, and keep 6–10 of them open with the `good first issue` label at any time. Suggested labels: `good first issue`, `help wanted`, `docs`, `testing`, `cli`, `platform`, `feature`, `advanced`.

**How to claim one (contributor):** comment on the issue saying you'd like to work on it, ask any questions, then open a PR that references it. Read [CONTRIBUTING.md](../CONTRIBUTING.md) first.

---

## Docs and community

### 1. Add screenshots and a demo GIF to the README
**Labels:** `good first issue`, `docs` · **Effort:** small · **Where:** `docs/assets/`, `README.md`

The README has no visuals. Record the TUI (`moss inspect some.moss` or the dashboard) on Linux or Windows and add 2–3 images plus a short demo (create → attach → copy files → clean) under ~5 MB.

- [ ] Images/GIF checked into `docs/assets/`
- [ ] README embeds them below the intro
- [ ] Works on both light and dark backgrounds

### 2. Write `docs/TROUBLESHOOTING.md`
**Labels:** `good first issue`, `docs` · **Effort:** small

Collect the errors people actually hit and how to fix them: Linux `permission denied` on mount, mountpoint busy / already mounted, missing `fuse3`, `AllowOther` and `/etc/fuse.conf`; Windows Dokan not installed, driver errors, where `moss.log` is; WSL notes; build errors (missing MSVC linker, missing `libfuse3-dev`).

- [ ] Each entry has symptom → cause → fix
- [ ] Linked from the README requirements section

### 3. Add `CHANGELOG.md`
**Labels:** `good first issue`, `docs` · **Effort:** small

Use the Keep a Changelog format and backfill `0.1.0` and `0.2.0` from git history and the README. Add a "How to update this file" note to the PR template or CONTRIBUTING.

### 4. Write a comparison doc: Moss vs ISO, zip, tar, squashfs, VHD
**Labels:** `good first issue`, `docs` · **Effort:** small · **Where:** `docs/COMPARISONS.md`

Explain when Moss is a good fit (writable, mountable single file without extraction) and when it isn't (read-only distribution, compression, cross-platform tooling). Keep it factual and link it from the README.

### 5. Write a formal format specification with a test vector
**Labels:** `help wanted`, `docs` · **Effort:** medium · **Where:** `docs/FORMAT.md`, `tests/fixtures/`

Turn the format summary in [ARCHITECTURE.md](ARCHITECTURE.md) into a precise spec independent of this codebase: byte offsets, validation rules, error cases, legacy v1. Include a tiny `.moss` fixture (one file, one directory) plus a hex dump walkthrough so third-party implementations can be tested.

### 6. Translate the README
**Labels:** `good first issue`, `docs`, `i18n` · **Effort:** small · **Where:** `docs/i18n/README.<lang>.md`

One issue per language (Spanish, Korean, Japanese, German, Portuguese, …). Translate the README and add a language switcher line at the top; native speakers only, please.

---

## Testing and reliability

### 7. Unit tests for `normalize_virtual_path`
**Labels:** `good first issue`, `testing` · **Effort:** small · **Where:** `src/storage.rs`, `tests/`

Add table-driven tests for: empty path, leading/trailing slashes, backslashes, `.` and `..` segments, duplicate slashes, absolute-looking paths, non-ASCII names, and over-long paths. Document the intended normalization rules in comments.

### 8. Property-based round-trip tests with `proptest`
**Labels:** `help wanted`, `testing` · **Effort:** medium · **Where:** `tests/`, `Cargo.toml` (dev-dependency)

Using `proptest`, generate random file trees (paths, contents, delete/rename sequences) and assert the archive matches an in-memory `HashMap` model after each operation and after reopening the file. Include occasional `compact()` calls.

### 9. Add a fuzz target for the archive parser
**Labels:** `help wanted`, `testing` · **Effort:** medium · **Where:** new `fuzz/` crate (`cargo-fuzz`)

Fuzz `moss::storage::Moss::open` with arbitrary bytes and assert it never panics (errors are fine). Add `fuzz/README.md` with run instructions and an optional nightly CI job. Report and fix any panic found as separate issues.

### 10. Test loading legacy v1 archives
**Labels:** `good first issue`, `testing` · **Effort:** small–medium · **Where:** `tests/legacy_test.rs`

Build a v1-format archive fixture (see `load_legacy_index` in `src/storage.rs` and the legacy section of [ARCHITECTURE.md](ARCHITECTURE.md)), open it, verify entries and file contents, and verify it is migrated to v2 on the next checkpoint.

### 11. Tests for `rename_prefix` and `remove_prefix` edge cases
**Labels:** `good first issue`, `testing` · **Effort:** small · **Where:** `tests/`

Cover: nested directories, renaming onto an existing path, moving a directory into itself (must error), deleting a directory prefix removes its children, no-op renames, and names that share a prefix without being children (`foo` vs `foobar`).

### 12. Add code coverage to CI
**Labels:** `good first issue`, `testing` · **Effort:** small · **Where:** `.github/workflows/ci.yml`

Add a job using `cargo-llvm-cov` that uploads an lcov report as a build artifact (and optionally to Codecov). Add the coverage badge to the README once it has run on `main`.

### 13. CLI integration tests with `assert_cmd`
**Labels:** `help wanted`, `testing` · **Effort:** medium · **Where:** `tests/cli_test.rs`, `Cargo.toml` (dev-dependency)

Add dev-dependencies `assert_cmd` and `predicates` and test `moss create`, `clean`, help output, and error cases (missing file, existing file, unknown command) including exit codes. Coordinate with the exit-code cleanup issue.

---

## CLI and UX

### 14. Add `--help`, `-h`, `help`, `--version`, `-V`
**Labels:** `good first issue`, `cli` · **Effort:** small · **Where:** `src/main.rs`

Help currently only appears on errors. Make help explicit and complete (all subcommands with examples), exit `0` for help and version, and print the version from `CARGO_PKG_VERSION` (+ `BUILD_NUMBER` if useful).

### 15. Return non-zero exit codes on errors
**Labels:** `good first issue`, `cli` · **Effort:** small · **Where:** `src/main.rs`

Several error paths print a message and return `Ok(())` (exit code 0): creating an existing archive, attaching a missing archive, unknown commands, missing arguments. Return a non-zero exit code and a consistent `error: ...` message so scripts can detect failures.

### 16. Add `moss list <file.moss> [--json]`
**Labels:** `good first issue`, `cli` · **Effort:** small–medium · **Where:** `src/main.rs` (+ helper in `storage.rs` if needed)

Non-interactive listing for scripts and quick checks: kind, size, modified time, and path for every entry, sorted by path or with `--json` for machine-readable output. Include a test using a small archive.

### 17. Add `moss stats <file.moss> [--json]`
**Labels:** `good first issue`, `cli` · **Effort:** small–medium

Report: file size, entry count, live payload bytes, dead bytes (removed/overwritten data plus old indexes), and a rough reclaimable percentage. This pairs naturally with `clean` and helps users see when to compact. Unit-test the byte accounting on a crafted archive.

### 18. Add `moss extract <file.moss> <dest-dir>`
**Labels:** `help wanted`, `cli` · **Effort:** medium · **Where:** `src/main.rs`, `src/storage.rs`

Extract archive contents to a directory without mounting. Required: reject or sanitize any path that would escape `<dest-dir>` (`..`, absolute paths, drive prefixes on Windows), create parent directories, write files, and preserve modification times where feasible. Add tests for normal and malicious paths.

### 19. Add shell completion scripts
**Labels:** `good first issue`, `cli`, `docs` · **Effort:** small · **Where:** `completions/`

Add completion scripts for bash, zsh, fish, and PowerShell covering the subcommands (`create`, `attach`, `clean`, `inspect`, `mount-helper`, `tui`) and file paths where appropriate. Document installation in the README.

### 20. Write a man page
**Labels:** `good first issue`, `docs` · **Effort:** small · **Where:** `docs/man/moss.1`

A standard troff man page documenting name, synopsis, subcommands, examples, files (`moss.log`), and platform notes. Add a "Manual page" install snippet to the README.

### 21. Human-readable sizes in CLI output
**Labels:** `good first issue`, `cli` · **Effort:** small · **Where:** `src/main.rs`

`clean` prints raw byte counts. Format sizes like `9.2 GB` / `12.4 MB` (with raw bytes still available) across `clean`, `stats`, and `list` output. Keep the formatting helper tested.

---

## Platform and packaging

### 22. Release workflow for prebuilt binaries
**Labels:** `help wanted`, `platform` · **Effort:** medium · **Where:** `.github/workflows/release.yml`

On a `v*` tag, build release binaries for Linux x86_64 (and aarch64 if straightforward), and Windows x86_64; archive them with README/LICENSE and attach them to the GitHub Release. The repo has a `build-all.sh` sketch for cross builds. Document the download links in the README once working.

### 23. Make macOS support explicit
**Labels:** `help wanted`, `platform` · **Effort:** medium

CI has an advisory macOS build. Make it pass reliably, decide and document what works on macOS (storage + TUI vs mounting), remove `continue-on-error` when green, and update the platform table in the README.

### 24. Windows ARM64 support
**Labels:** `advanced`, `platform`, `help wanted` · **Effort:** large

The current `dokan-sys` build script supports only x86/x64 targets. Get a release build working for `aarch64-pc-windows-msvc` (vendor or patch `dokan-sys` properly and commit the patch under `vendor/` with a README explaining the change), or document clearly why it is blocked. Remove the "not supported" row in the README when done.

### 25. Add a Nix flake
**Labels:** `good first issue`, `platform` · **Effort:** small–medium · **Where:** `flake.nix`

Provide a flake with `packages.<system>.moss` and a dev shell (`rustc`, `cargo`, `pkg-config`, `fuse3`). Verify `nix build` and document usage in the README.

### 26. Add an AUR PKGBUILD (or Scoop / winget manifest)
**Labels:** `good first issue`, `platform` · **Effort:** small · **Where:** `packaging/`

One issue each: `packaging/aur/PKGBUILD` building from the release tarball, and/or `packaging/scoop/moss.json` + `packaging/winget/` manifests for Windows. Best done after the release workflow exists.

### 27. Add a Dockerfile for CLI use
**Labels:** `good first issue`, `platform` · **Effort:** small · **Where:** `Dockerfile`

Multi-stage build (Rust builder → slim runtime) producing an image with the `moss` binary for creating/cleaning/inspecting archives. Document that mounting requires extra privileges and FUSE access; add build/run instructions to the README.

---

## Features and engine work

### 28. Add `moss fsck <file.moss>`
**Labels:** `help wanted`, `feature` · **Effort:** medium–large · **Where:** `src/storage.rs`, `src/main.rs`

A read-only integrity checker (with optional `--repair` later): validate header and magic, walk the index, detect out-of-bounds or overlapping payload ranges, count orphaned/dead bytes, and print a readable report with a non-zero exit code on corruption. Add tests with hand-corrupted archives.

### 29. Streaming reads and writes for large files
**Labels:** `advanced`, `feature`, `help wanted` · **Effort:** large · **Where:** `src/storage.rs`, both drivers

`read_file` loads an entire entry into a `Vec<u8>`. Add range-based APIs (`read_range(path, offset, len)`, streaming writer) and use them in the FUSE and Dokan drivers so multi-GB files do not need to fit in memory. Include tests for partial reads and appends.

### 30. Per-entry checksums in the index
**Labels:** `advanced`, `feature` · **Effort:** large (format change)

Add a checksum (e.g. CRC32C) per entry so silent corruption and bit rot can be detected, and have `fsck`/reads report mismatches. This changes the on-disk format: write a short proposal in the issue first, bump the format version, keep v1/v2 readable, and update [ARCHITECTURE.md](ARCHITECTURE.md).

### 31. Add benchmarks
**Labels:** `good first issue`, `feature`, `testing` · **Effort:** medium · **Where:** `benches/` (criterion)

Benchmark writing 1,000 small files, writing one large file, read throughput, index checkpoint cost with many entries, and `compact()` time. Publish a results table in the README or `docs/BENCHMARKS.md` and compare against `zip` on the same machine.

### 32. Optional per-entry compression
**Labels:** `advanced`, `feature` · **Effort:** large

Design an opt-in compression flag (e.g. zstd) stored per entry in the index, leaving existing archives untouched. Start with a design comment in the issue: index format change, how `read_file` and drivers decompress, and how `compact` handles it.

### 33. Native GUI prototype
**Labels:** `help wanted`, `feature` · **Effort:** large · **Where:** new workspace member (e.g. `gui/`)

Prototype a native desktop UI with egui (or similar) on top of the `moss` library: list storages, browse/preview files, create/attach/clean. No requirement to share code with the TUI beyond `storage`. Post screenshots in the PR.

---

## Maintainer-only tasks (not for contributors)

- [ ] Commit the patched `vendor/dokan-sys` crate (or confirm the stock crate is sufficient) so the repo builds on Windows ARM64.
- [ ] Set up labels (`good first issue`, `help wanted`, `docs`, `testing`, `cli`, `platform`, `feature`, `advanced`, `needs-triage`, `bug`, `enhancement`).
- [ ] Turn on GitHub Discussions for Q&A and showcase posts (optional).
- [ ] Pin 1–2 "start here" issues and add repo topics (`rust`, `filesystem`, `fuse`, `dokan`, `archive`, `cli`, `tui`).
