# Launch and contributor-growth playbook

Goal: get **20+ unique external contributors with merged pull requests** (target 25 for buffer) in the 12 months before applying to the Claude for Open Source program. The maintainer's earliest application date is **2027-04-23**, so the working target is to have ~25 external merged-PR authors by **2027-04-20**.

This file is for the maintainer. Drafts are starting points — rewrite in your own voice before posting.

## Phase 0 — Before announcing anything

- [ ] Push the contributor-readiness changes (`CONTRIBUTING.md`, issue templates, CI, rewritten README) and confirm CI is green on `main`.
- [ ] Set the GitHub repo description and topics: `rust`, `filesystem`, `fuse`, `dokan`, `archive`, `mount`, `cli`, `tui`.
- [ ] Add a social preview image (repo Settings → General → Social preview) and a pinned "Start here" issue.
- [ ] Create labels: `good first issue`, `help wanted`, `bug`, `enhancement`, `docs`, `testing`, `cli`, `platform`, `feature`, `advanced`, `needs-triage`.
- [ ] File the first **10–12 issues** from [GOOD_FIRST_ISSUES.md](GOOD_FIRST_ISSUES.md) (mix of `good first issue` and `help wanted`). Paste each title/body as its own issue.
- [ ] Enable GitHub Discussions (optional but useful for Q&A and "show your setup" posts).
- [ ] Push a version tag matching `Cargo.toml` (e.g. `v0.2.0`): the Release workflow builds Linux x86_64 and Windows x86_64 binaries, smoke-tests them, and publishes them on the GitHub Release with `SHA256SUMS.txt`. Check the release page once it finishes.
- [ ] Add a 20–60 second demo GIF at the top of the README (create → attach → drag files in → unmount → clean).

## Phase 1 — Launch posts (do one every 2–4 days, not all at once)

Reply to every comment for the first few hours; be online when you post.

1. **Hacker News — Show HN**
   - Title: `Show HN: Moss – a writable, mountable single-file archive`
   - First comment draft:

     > I built Moss because I wanted an ISO-like single file that I could actually write to. It packs files and folders into one `.moss` file that mounts as a drive on Windows (Dokan) or a directory on Linux (FUSE): copy files in, edit, delete, unmount, share the file. Under the hood it is an append-only format with a versioned index; deletes only unlink data, and `moss clean` compacts the archive (reclaimed 9 GB from one of mine in seconds).
     >
     > It is early alpha (0.2.x), written in Rust, and the Windows driver is the newest part. Linux and Windows x86_64 builds work; macOS and ARM64 Windows are not there yet. I would love feedback on the format and help from contributors — there is a list of scoped starter issues in `docs/GOOD_FIRST_ISSUES.md`. AMA!

2. **r/rust** — read the subreddit's self-promotion rules first. Framework: what it is, how it works (FUSE/Dokan + Rust crates used), what's hard/interesting about the format, what kind of help you want. Link the repo and good-first-issues.
3. **r/selfhosted** and **r/DataHoarder** — angle: "single-file writable archive you can mount, no extraction step"; ask what features they would need.
4. **Lobsters** — link to the repo or a short write-up of the append-only format, tag `rust`, `filesystems`, `show`.
5. **Rust users forum → "Share your project"** and **This Week in Rust** (submit the project via their call for community updates).
6. **Awesome-list PRs** — add Moss to relevant `awesome-rust` / file-system / CLI-tools lists (follow each list's contribution rules).

Post titles that work: lead with the problem ("A writable single-file archive you can mount like an ISO"), not the implementation.

## Phase 2 — Convert users into contributors (the part that actually earns the threshold)

- [ ] Reply to **every** issue and PR within **24–48 hours**. A quick "yes, want to send a PR?" turns bug reports into merged PRs.
- [ ] When someone reports a bug with an obvious fix, invite them to open the PR with a pointer to the exact file/line.
- [ ] Keep 6–10 open `good first issue`s at all times; restock from `docs/GOOD_FIRST_ISSUES.md` whenever the count drops.
- [ ] Tag first-time contributors in release notes and say thank you publicly in the release description.
- [ ] Ask contributors what they want next after merging their PR — they often send a second one.
- [ ] Write a monthly "Moss update" post (short) linking merged PRs and their authors.
- [ ] Keep contributing yourself: make sure there is a commit, PR, review, or release in the last 90 days at all times.

## Tracking

Check weekly (Mondays):

- Unique external authors with merged PRs: `https://github.com/parku8it/TheMossProject/pulls?q=is%3Apr+is%3Amerged+-author%3Aparku8it`
- Contributors graph: repo → Insights → Contributors
- Stars, forks, clones (Insights → Traffic), open issues, new contributors this week

| Week ending | External merged-PR authors | Merged PRs | Stars | Notes |
|---|---|---|---|---|
| 2027-01-04 | 0 | 0 | 1 | Prep: docs, CI, first issues |
| 2027-01-11 | | | | |
| … | | | | |
| **2027-04-20** | **target 25** | | | |

Store the weekly number in the table above (commit it to this file) so progress is visible.

## Phase 3 — Application (April 23, 2027, after 12:36 UTC)

Apply at the program page's **Apply now** button (`claude.com/contact-sales/claude-for-oss`). Sign in with GitHub, add your email, a short "how I'll use Claude Ultra" blurb, and a ≤500-word explanation including:

- `TheMossProject` (Rust, Apache-2.0), what it does, link.
- **N unique external contributors with merged PRs in the last 12 months** (link the merged-PR search query above), with 2–3 examples of substantive contributions.
- Any merged PRs you authored in other people's repos (link the same search with `author:parku8it`).
- Recent activity (last 90 days) and what you plan to use Claude Ultra for.

Do not apply before the account is two years old, do not submit duplicates, and never buy stars/downloads/PRs or swap PRs — the program terms disqualify for artificial inflation and you would lose the subscription and your reputation.
