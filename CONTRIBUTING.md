# Contributing to The Moss Project

Thanks for being here! Moss is an early-stage project and every contribution matters — a bug report from your machine, a docs fix, a test, a new platform, or a feature.

By participating you agree to our [Code of Conduct](CODE_OF_CONDUCT.md). Security issues should follow [SECURITY.md](SECURITY.md), not the public issue tracker.

## Ways to contribute

- **Use Moss and report what breaks** — include your OS, how you built it, and exact steps to reproduce.
- **Pick up a starter issue** — see [docs/GOOD_FIRST_ISSUES.md](docs/GOOD_FIRST_ISSUES.md) or the [`good first issue`](https://github.com/parku8it/TheMossProject/labels/good%20first%20issue) label.
- **Improve docs** — README, troubleshooting guides, the format specification, translations.
- **Test on your platform** — Linux distros, WSL, Windows versions, filesystem edge cases.
- **Build integrations** — packaging (AUR, Scoop, winget, Nix), release binaries, benchmarks.
- **Implement features** — check the roadmap and open an issue first so we can agree on the design.

## Development setup

1. Install Rust with [rustup](https://rustup.rs). CI tests stable Rust on Linux and Windows.
2. Clone and build:

   ```bash
   git clone https://github.com/parku8it/TheMossProject.git
   cd TheMossProject
   cargo build
   ```

3. Platform extras:
   - **Linux:** `fuse3` and `libfuse3-dev` (Debian/Ubuntu) or `fuse3-devel` (Fedora) for the FUSE driver.
   - **Windows:** [Dokan 2.x](https://github.com/dokan-dev/dokany/releases) plus the MSVC build tools for mounting. `cargo build` also works without Dokan installed (the Dokan library is compiled from source by `dokan-sys`), but mounting needs the Dokan driver.

Useful commands:

```bash
cargo fmt                      # format (CI enforces this)
cargo test                     # run the test suite
cargo clippy --all-targets     # lints (currently advisory)
cargo build --release          # optimized binary in target/release/
```

> Mounting requires elevated rights on some systems (Linux FUSE permissions, Windows Dokan). The test suite never mounts anything, so `cargo test` works in CI and containers.

## Project layout

| Path | What lives there |
|---|---|
| `src/storage.rs` | Archive engine: on-disk format, index, checkpoints, compaction. **Start here.** |
| `src/main.rs` | CLI argument parsing and command dispatch |
| `src/tui.rs` | Terminal dashboard (ratatui + crossterm) |
| `src/fuse_driver.rs` | Linux/Android FUSE filesystem driver |
| `src/windows_driver.rs` | Windows Dokan filesystem driver |
| `src/lib.rs` | Module exports |
| `tests/` | Integration tests |
| `docs/ARCHITECTURE.md` | Module map and binary format notes |
| `docs/GOOD_FIRST_ISSUES.md` | Scoped starter tasks anyone can claim |

Most contributions touch only `main.rs`, `tui.rs`, docs, or `storage.rs` helpers — you do not need to understand the filesystem drivers to help.

## Finding something to work on

1. Look through [issues](https://github.com/parku8it/TheMossProject/issues) — especially `good first issue` and `help wanted`.
2. Found a bug that isn't listed? Open an issue (or a PR with a test if the fix is obvious).
3. **Comment on the issue** to say you are working on it, and ask questions early. The maintainer aims to respond within 48 hours.
4. For anything larger than a small fix, open an issue first so we can agree on the approach before you invest time.

## Pull request workflow

1. Fork the repo (or create a branch if you have write access) and branch from `main`:

   ```bash
   git checkout -b fix/attach-error-message
   ```

2. Keep pull requests **small and focused** — one logical change per PR. Unrelated formatting changes make review harder.
3. Run `cargo fmt` and `cargo test` before pushing.
4. Write a clear PR description: what changed, why, how you tested it, and `Fixes #<issue>` if applicable. Screenshots or terminal output are welcome for TUI changes.
5. A maintainer reviews every PR. Expect feedback within a couple of days; small PRs usually merge fastest.

### Commit messages

Short imperative summary line (`add moss list command`, `fix: clean leaves temp file behind`), with a body explaining the *why* when it isn't obvious. Squashing is fine.

### Tests

- Changes to `storage.rs` need unit or integration tests in `tests/` (write/read round-trips, edge cases, error paths).
- Changes to the CLI need a test or exact manual verification steps in the PR.
- Driver changes (`fuse_driver.rs`, `windows_driver.rs`) are hard to cover in CI — describe your manual test procedure (OS, filesystem operations performed) in the PR.
- Do not write tests against hard-coded paths like `/tmp/...`; use `std::env::temp_dir()` and unique names (Windows CI runs the same suite).

### Changing the file format

The `.moss` format is versioned and must stay backwards compatible with existing archives (v1 legacy indexes and v2). Format changes need:

- A written proposal in an issue **before** implementation.
- A bump of `VERSION` (or a new legacy loader) and handling for older files.
- Documentation in `docs/ARCHITECTURE.md` and test archives/fixtures.

## Review and merge

- The maintainer (@parku8it) aims to review PRs within 48 hours and give clear next steps.
- Stale PRs with unanswered questions get a friendly nudge; you can also close and reopen if you need to step away.
- Trivial or automated PRs (whitespace-only changes, mass typo sweeps, bot spam) will be closed. Real fixes and real tests are always welcome.

## Recognition

Every merged contributor is credited in the release notes for the version that includes their work. Thank you for making Moss better.
