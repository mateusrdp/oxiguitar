# Contributing to OxiGuitar

Thank you for helping. Pull requests are welcome from anyone; the maintainer, Mateus Rocha de Paula ([@mateusrdp](https://github.com/mateusrdp)), reviews them.

Before a large change, open an issue or a discussion so we can agree the approach. [ROADMAP.md](ROADMAP.md) shows what is planned, [ARCHITECTURE.md](ARCHITECTURE.md) how the code fits together, and [docs/adr/](docs/adr/) why.

## Branches and pull requests

- `develop` is where work lands. Branch from it (`feat/gp5-reader`, `fix/tie-crash`) and open your pull request against it.
- `main` holds reviewed milestones. Only the maintainer merges into it and tags releases.
- Feature branches are squash-merged into `develop`; `develop` is merged into `main` with a merge commit.
- CI must be green. The `ci-success` check sums up every other job ([What CI tests](#what-ci-tests)).
- One pull request carries the code, its tests, its documentation and any credit updates together.

## What CI tests

The maintainer tries OxiGuitar by hand on Linux only, so that is what a change is tested on while it is being made. Every system gets its turn before a release, when a fault can still be fixed on `develop`. CI's first job, "What to test", decides, and the run's summary says why:

| Change | What runs |
| --- | --- |
| A pull request, or a push to `develop` | Lints and the tests on Linux; if the packaging changed, the `.deb` packages for x86_64 |
| Documents only | Nothing |
| A push of files that passed already, such as a merge | Nothing |
| The label `skip-tests`, for a change that only shows, such as a caption | Lints, which also compile the code |
| The labels `test-windows` and `test-macos` | That system too |
| Actions > CI > Run workflow, or Release packages | The systems you name, on the branch you choose |
| The Release button, before it changes anything | Everything, on every system, every package |

Formatting, licences and the release script are checked every time. Labels are read each time CI runs: after adding one to an open pull request, choose **Re-run all jobs** on its CI run.

If you changed something that only Windows or macOS runs, ask for that system in the pull request.

A job GitHub had no machine for, which happens most with Macs, is run again by itself. A job that ran and failed never is: it needs a look.

The rules live in oxiguitar-packages ([`scripts/ci/plan.sh`](https://github.com/mateusrdp/oxiguitar-packages/blob/main/scripts/ci/plan.sh)), one copy for every repository.

## Tests for every feature

Every feature has tests, and a row on the manual's Features page (`docs/manual/src/features.md`) naming them. A pull request that adds or changes a feature, or a plugin, adds or updates both. Before opening it, run `python3 scripts/test-all.py --corpus DIR`: everything must pass. CI checks the Features page on every system it tests; the full run, on your own corpus, is yours, since the corpus is never uploaded.

You keep the copyright on what you contribute. Your name goes in [CREDITS.md](CREDITS.md) with your first merged contribution.

## Code standards

- **Rust only.** Every line we write is Rust and every dependency is a Rust crate. The only exceptions are the operating system's own libraries for windows, graphics and audio. C and C++ projects are references to read and port from, never libraries to link.
- **Crates Debian has.** OxiGuitar aims for Debian's main archive, which builds only from crates Debian packages ([docs/debian.md](docs/debian.md)). Given a choice between crates, take one Debian unstable has; the Debian workflow's weekly audit shows which.
- **The newest versions, one copy each** (Mateus, 23 Nov 2026). Every dependency on its newest release; where that would put a second copy of a library in `Cargo.lock` (because a library we use still takes an older one), the newest release that keeps one copy. Where a version is held back, `Cargo.toml` says why, with an `Upstream` note (below), and what to move when. A plain `cargo update` can undo a hold kept only in the lock (flate2, nix): `Cargo.toml` says which, and the `--precise` command.
- **Formatting and lint:** `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` must be clean.
- **Libraries exactly as published** (Mateus, 25 Oct 2026). Every dependency is the released version, used as it is: no fork, no `[patch]`, no vendored or edited copy. Never plan on a change upstream or wait on a pull request elsewhere. What a library lacks is added only in our own code on top of it: wrapping it, preparing what it is given, or processing what it returns. When a gap can't be closed that way, say plainly what it costs and propose our own code or another library.
- **No panics on user input.** Readers return errors that name the file and the byte position or element where things went wrong (FMT-1). Reader crates deny `unwrap`, `expect`, `panic!` and unchecked indexing outside tests.
- **No `unsafe`.** The workspace forbids it. The one exception is the plugin interface (ADR 0008): the host's loader (`crates/oxiguitar-host/src/loader.rs`) and the SDK's export glue (`crates/oxiguitar-plugin/src/glue.rs`, with the two attributes `export_plugin!` generates). Their crates deny `unsafe_code` and allow it in that one module; every `unsafe` block carries a `// SAFETY:` comment saying why it is sound, and changes to either file are reviewed line by line. A test (`crates/oxiguitar-plugin-test/tests/unsafe_audit.rs`) fails if `unsafe` is allowed anywhere else. Plugin crates deny it too (not forbid, so `export_plugin!` can allow its attributes). If something else truly needs `unsafe`, open a discussion first.
- **Document public items.** `missing_docs` is on.
- **Minimum Rust version:** 1.99 (`rust-version` in `Cargo.toml`), built with Rust from [rustup](https://rustup.rs) rather than a distribution's package (Mateus, 24 Oct 2026). CI tests that version and the latest stable. Raise it only when something needs it, in a pull request of its own: Debian's archive builds with the rustc Debian unstable has (1.97 in October 2026), so before OxiGuitar can be uploaded there, unstable must have caught up with ours ([docs/debian.md](docs/debian.md)).
- **Exact time.** Durations are exact fractions; never use floating point for musical time.
- **Edits are commands.** Every change to a score goes through a reversible command, so undo and redo always work.
- **Privacy.** No telemetry, analytics, crash uploads or background requests, ever, and no downloads: sound sets, models and plugins are files the user places (Mateus, 21 Oct 2026). The only network use planned is an update check the user starts. CI enforces this (NET-5).

## Quirks

[docs/quirks.md](docs/quirks.md) lists what costs time in our libraries, tools and target systems. Read the section you are about to work in, and add what you find in the same pull request.

## Known platform gaps

Features that don't work on one system because of a library we build on, with the ADR that explains why. They are accepted for good (Mateus, 25 Oct 2026): nothing is planned on a library changing, and no upgrade is checked for them.

| Feature | Missing on | Why | ADR |
| --- | --- | --- | --- |
| Drop a file on the window to open it | Wayland | winit 0.30 has no drag and drop on Wayland, and Slint 1.19 passes no OS drops on. A workaround would need `unsafe` code and polling, which we rejected | [0006](docs/adr/0006-wayland-file-drops.md) |
| Double-click a file in Finder (or Open With, or drop on the Dock icon) to open it | macOS | macOS sends these as Apple Events to the application delegate; winit 0.30 and Slint 1.19 report none, and a delegate of our own would need `unsafe` Objective-C glue, which we rejected | [0007](docs/adr/0007-macos-open-document-events.md) |

## Design principles

These come from Mateus's decisions and apply to every pull request.

- **No polling, ever** (Mateus, 17 and 18 Oct 2026). Nothing may wake up on a timer to check whether something happened: not a file, a queue, a socket or another library's state. Code reacts to events the operating system or a library delivers, or it waits on a channel, a condition or a file descriptor that wakes it. A one-shot timer for something that really is about time (a message that fades after ten seconds, a double-click window) is not polling. If the only way to learn about an event is to poll, the feature is left out and the gap documented, as ADRs 0006 and 0007 show.
- **Wayland first** (Mateus, 19 Oct 2026; ADR 0009). When the Wayland and X11 builds pull different ways, the Wayland build gets the clean, native solution; fallbacks and workarounds belong in the X11 build, which will be dropped. Each build turns on only its own windowing backend, and CI checks it (`scripts/check-display-crates.sh`).
- **Our code never looks at the environment to choose what to do** (Mateus, 17 Nov 2026; ADR 0011). No "if Wayland do this, else do that" in the app or in our own plugins: what differs between platforms or display systems is chosen when building (Cargo features, `cfg`), and each build knows what it is. CI fails if the core's Rust code names a session variable such as `WAYLAND_DISPLAY`. If one of our plugins depends on the environment, that is handled in the plugin, never in the app. Libraries are theirs: we delegate to them fully. Other people's plugins may, but shouldn't: the plugin guide discourages it, and nothing checks it. Code meant to run that a library's bug stops (file drops on Wayland, winit 0.30) is not a breach.
- **The core owns nothing of a plugin** (Mateus, 17 Nov 2026; ADR 0012). What a plugin shows, keeps or decides is the plugin's: the core offers generic places and services (tabs, dialogs, tools, menus, footer messages, settings storage, track sections), never a part made for one plugin or one kind of plugin. A plugin's settings are in a dialog of its own.
- **No hacks.** A workaround that races another library's event loop, or needs `unsafe` to borrow its internals, is not acceptable. Document the gap and what it costs, and list it under "Known platform gaps" above.
- **As fast as it can be.** Start-up, opening a file and drawing are measured (`docs/testing.md`, "Speed budget"). Do work when it is needed, not up front, and off the UI thread.
- **Elegant over clever.** Code is read far more often than written: prefer the plain, obvious shape that a new contributor can follow and maintain.
- **Don't be too smart** (Mateus, 16 Oct 2026). Show what the file says; anything that changes it is an explicit action the user picks.

## File headers

Every source file we write starts with:

```rust
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors
```

The plugin interface and the SDK (`crates/oxiguitar-plugin-api`, `crates/oxiguitar-plugin`) are the exception: they are MIT OR Apache-2.0, so that plugins built on them may use any GPL-compatible licence, and their files start with `// SPDX-License-Identifier: MIT OR Apache-2.0`. Code from the GPL crates must never be copied into them.

A file ported or adapted from another project keeps that project's license and copyright, and says where it came from:

```rust
// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors
// Copyright (C) MuseScore Limited and others
// Ported from MuseScore src/engraving/layout/v0/beamlayout.cpp at <commit>
```

Add the project to [CREDITS.md](CREDITS.md) in the same pull request. Nothing may be copied from Guitar Pro: no code, icons, fonts, sounds or sample songs.

## Test files

[docs/testing.md](docs/testing.md) describes the kinds of tests and the quality gates (speed budget, visual regression, fuzzing).

- **Public fixtures** (`fixtures/`) are files we made ourselves or that carry a license allowing redistribution. Each one is listed in `fixtures/README.md` with its origin.
- **The private corpus** — community transcriptions of unclear ownership — is never committed. `corpus/MANIFEST.toml` lists names and checksums only. Never add such a file to the repository, even temporarily.

### Checking what OxiGuitar writes, in Guitar Pro and elsewhere

`fixtures/guitar-pro-check/` holds the .gp files OxiGuitar's writer makes of every reference song and of the test song in every format, with what each conversion lost (`conversions.txt`). They are there so anyone can open them in the program and version they have, on the system they have, and report what looks wrong. That covers Guitar Pro 7 or 8, older and newer releases, Windows, macOS, Wine, and other programs that read .gp (MuseScore, TuxGuitar, alphaTab, Songsterr). Each file says what it tests in its score information (File → Score Information in Guitar Pro, under Instructions), and `fixtures/reference/README.md` lists them all.

When you check them:

- Say which program, version and system you used, and which file and bar looks wrong. A screenshot helps, and so does the file as your program saves it again.
- A file that tests how OxiGuitar shows a score (its layouts, paper size, dark page, the tracks shown) looks ordinary elsewhere. Its instructions say so.
- Known differences that are other programs' bugs, not ours, are listed in `fixtures/guitar-pro-check/README.md`.

After changing the writer or the reference songs, run `scripts/guitar-pro-check.sh` in [oxiguitar-guitarpro](https://github.com/mateusrdp/oxiguitar-guitarpro) (the Guitar Pro plugins live there since #165) to write the files again; a test here (`cargo test -p oxiguitar-testgen --test guitar_pro_check`, which reads and writes through the latest released plugin) fails until they match the writer.

## Adding a file format

Every format is its own plugin, and every plugin has a repository of its own (#165); the core recognises no format itself (docs/design/plugins.md). `github.com/mateusrdp/oxiguitar-guitarpro` shows the shape, and `docs/plugins/template/` is a starting point.

1. Write down what you learn about the format in `docs/formats/<format>.md`.
2. Write the reader in the plugin's repository. It recognises the format from its contents (FMT-6), never from the extension, fills the score model, and records anything it cannot represent in the import log (FMT-2).
3. Make the plugin from the template: a crate with the feature `oxp = []`, depending on the SDK (a git dependency on a tag of this repository), and a `manifest.json` whose signatures recognise the format without loading the plugin (the host picks a plugin by them; the extensions only decide which report a refused file asks for).
4. Add small public fixtures and tests; `oxiguitar_plugin_test` checks the plugin against the contract. Run the private corpus locally if you have it.
5. Writers come with round-trip tests (FMT-4) and loss warnings for lossy formats (FMT-3).
6. A new fuzz target for the reader, and the plugin in `fuzz/fuzz_targets/plugin_dispatch.rs`.
7. If the plugin joins the basic set we publish, it goes into every download by itself (the Windows zip, the .dmg's app, the AppImage, and the `oxiguitar-plugins-basic` .deb and .rpm); raise the plugin counts the release workflow checks (`.github/workflows/release.yml`) and add it to the list in `scripts/package/plugins-README.txt`. Releases attach no plugin on its own (docs/design/plugins.md, "Distribution").

## Adding an effect

1. Add it to the model, attached to the beat or note it acts on.
2. Teach each reader and writer about it, or record in the import log that they can't.
3. Later milestones add its drawing (layout) and its sound (playback).

## Comments in the code

Comments are for the next person who debugs or changes the code: they record what the code can't say by itself, so nobody does the same work twice or breaks a part they couldn't see from here.

- **Every file starts with a `//!` overview**: what it is for; the decisions behind its shape, with who decided and when if it was Mateus's call ("(Mateus, 23 Nov 2026)"); what was tried and dropped; and what else depends on it (the plugin interface's numbering, a golden file, a test, a script). Link the design note or ADR rather than copy it.
- **At the code, only what isn't obvious**: why this and not the plain way, a finding that cost time (a crash on a real file, a measurement), an invariant another part relies on. Not what the next line does.
- **Code shaped by what a library does or lacks says so with an `Upstream` note**, on one line where it starts:

  ```rust
  // Upstream (slint 1.19): Slint's ComboBox takes no typing, so this is a
  // field with a list. On update: if it gains an editable mode, use it.
  ```

  The crate is named as in `Cargo.lock`, and the version is as precise as it was checked: `slint 1.19` holds for any 1.19.x, `chordparser 4.0.4` only for 4.0.4. Say what the library does, what we do about it, and what to check when it moves. `python3 scripts/upstream-notes.py --list` lists every note; without `--list` it fails, in CI too, when `Cargo.lock` no longer has a version a note names. So the pull request that moves a library (Dependabot's too) shows the notes to read again: change the code if the gap is gone, and write the version you checked.
- `// SAFETY:` on every `unsafe` block, as above.

## Decisions

A significant decision — a dependency, a format strategy, a design rule — gets a short record in `docs/adr/`, numbered in order. Copy `docs/adr/0000-template.md`.
