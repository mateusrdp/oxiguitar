---
name: oxiguitar-plugin
description: Create, change, debug, test or package a plugin for OxiGuitar, the guitar tablature editor (.oxp files, the oxiguitar-plugin SDK, manifest.json). Use for a new file format, instrument, effect, performer, audio output, exporter, tool, palette button, panel, settings window or track section, and when a plugin doesn't load, isn't listed, clicks, or fails the contract suite.
license: GPL-3.0-or-later
---

# Writing an OxiGuitar plugin

A plugin is one `.oxp` file: a tar archive of `manifest.json`, a native Rust library and optional `ui/` and `assets/` folders. It depends on the SDK (`oxiguitar-plugin`), never on OxiGuitar's own crates' internals, and needs no change to OxiGuitar.

This skill is the short version. Read the page for your contribution before writing code:

- Plugin guide: https://mateusrdp.github.io/oxiguitar/plugin-guide/ (source: `docs/plugins/src/` in https://github.com/mateusrdp/oxiguitar)
- Quirks of the stack and systems: `docs/quirks.md` in the same repository
- The SDK's source, once `cargo fetch` has run: `~/.cargo/git/checkouts/oxiguitar-*/*/crates/oxiguitar-plugin/src/lib.rs`

Trust the source over this file when they disagree.

## 1. Choose the contribution

| The user wants | Manifest key | Guide page |
| --- | --- | --- |
| Open or save a file type | `formats` | formats |
| Make sound for tracks | `instruments` | instruments |
| Change a track's sound | `effects` (`follows_score` if marks drive it) | instruments |
| Play notes differently (timing, tuning, picking) | `performs` | playing |
| Send sound to a system or device | `services`, interface `audio-device` | services |
| Export audio | `exporters` | exporters |
| A menu entry, palette or toolbar button | `tools` | tools |
| Something other plugins or the command line can run | `tools` with `options`, and `hidden` | tools |
| A panel, window or track section | `views` and `ui` | ui, track-sections |
| React to the score, selection or playback | `events` | events |
| Draw on the page | `draws` | drawing |

If none fits, say so and point the user to https://github.com/mateusrdp/oxiguitar/issues. Don't work around the interface, and don't propose a core change that a plugin could do itself.

## 2. Start from the template

```sh
git clone --depth 1 --branch v1.0.0 https://github.com/mateusrdp/oxiguitar
cp -R oxiguitar/docs/plugins/template my-plugin && rm -rf oxiguitar
```

Use the newest release's tag. Then rename, all of these together:

- `Cargo.toml`: `name`
- `manifest.json`: `id` (lowercase, starting with the author's name, such as `jane.chord-finder`; never `oxiguitar.`; never changed after release), `name`, `description`, `authors`, `license`, `homepage`, `manual`
- `build-oxp.sh`: `NAME` and `LIBRARY` (the package's name with `_` for `-`)
- `.github/workflows/build.yml`: `NAME`
- `tests/contract.rs`: the file's name

Delete each contribution you don't need in three places: its module, its line in `impl Plugin`, its manifest entry.

Keep these as the template has them: the `oxp` feature, `crate-type = ["lib"]`, `unsafe_code = "deny"` (not `forbid`), and `panic = "unwind"` (the default).

## 3. Rules that hold everywhere

- **The manifest is the plugin's description.** OxiGuitar reads it without running code. Its `version` must equal the crate's, and `interface` is `"3.3"`.
- **Everything is `&self`, `Send + Sync`**, called from any thread, several at once. Keep state in a `Mutex` or atomics, and never hold a lock while calling the host.
- **Never panic on input.** Files are untrusted: check lengths, use `checked_*` arithmetic, and return an `Error` saying where.
- **Write errors for a musician**: "the file ends in the middle of bar 12".
- **No polling and no timers to check for something.** Use `events`, a channel or a condition variable.
- **Don't look at the environment to choose what to do.** Use `cfg`, Cargo features and the manifest's `conditions`.
- **No hidden network use.** If the plugin needs the network, the user must know and agree. The Flatpak has none by default.
- **Edits go through the host** (`Host::apply` with the revision you read), one undo step each.
- **One tag of the SDK in the whole tree.** Two give "expected `Host`, found `Host`".

## 4. By contribution

**Formats.** Recognised by contents, never by extension. The first plugin whose signature matches gets the file, with no fallback, so make signatures narrow. Report what the score can't hold in the reader's `log` and what the file can't hold in the writer's `losses`. A writer must accept the empty score. Every staff has one bar per master bar; string 1 is the highest. Fuzz a binary reader.

**Instruments and effects.** `prepare` runs off the audio thread: load, allocate and touch the samples' memory there. In `render`, `process`, `process_at` and `apply`: no allocation, lock, wait or system call. Use the sample rate you are given. Ramp changes over a few milliseconds. Add into an instrument's track buffers; change an effect's in place. Report `latency()`. Don't set a `#[global_allocator]`. `order`: 100 for pedals, 200 for amps, 300 for equalizers.

**Audio outputs.** Build on https://github.com/mateusrdp/oxiguitar-audio-cpal, at the same SDK tag and the same cpal version. On Linux, `libasound2-dev` is needed whatever the host. PipeWire also needs `libpipewire-0.3-dev` and `libclang-dev`, and doesn't build on Ubuntu 22.04. No PulseAudio plugin exists yet: cpal has the feature, but we haven't tried it.

**UI.** One `.slint` file, run by OxiGuitar's interpreter: write for the Slint version the guide names (1.19), with `std-widgets`. The plugin doesn't depend on Slint. Rust sets properties with `host.set_view` and receives callbacks in `Ui::callback`. Windows inherit `Window` or `Dialog`; panels, track sections and export options don't. A track section must fit about 230 px: no fixed widths, no caption beside a combo box. Struct fields arrive unordered.

**Settings.** A `window` view with OK and Cancel over a draft, opened by a tool with `"edits": false`; write with `set_settings` only on OK. It replaces the whole object, so read, change, write. What belongs to a track goes in a track section, whose settings are saved in the score's `.oxg` file.

**Tools.** `run` may be called with no score open. Return a sentence for the footer: `Level::Info` notifications aren't shown. Never call `run_tool` from inside `run`. A button takes a SMuFL symbol (`"U+E5E7"`) or up to five characters, never an image.

**Events.** Return quickly: other plugins wait. Score events carry no score, so ask `host.score()` once per revision. A score replacing another sends only `ScoreOpened`. An audio export sends no playback events.

## 5. Test

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings
cargo test          # unit tests, manifest check and the contract suite on the real .oxp
```

- Add unit tests with `Host::detached()`, and check the UI file with `oxiguitar_plugin_test::compile_ui_file`.
- Keep one contract test per crate: a system loads a library file once per process.
- Try a format with `oxiguitar-cli detect|info|render FILE`.
- To try it in the app, use a throwaway home, and ask the user before opening a window on their machine:

```sh
mkdir -p /tmp/og/plugins && cp target/oxp/NAME.oxp /tmp/og/plugins/
OXIGUITAR_HOME=/tmp/og oxiguitar
```

Restart OxiGuitar after every rebuild: plugins are never unloaded.

## 6. Package

`./build-oxp.sh` writes `dist/NAME-VERSION-SYSTEM-ARCH.oxp`. The template's workflow builds all five files (Linux and Windows on x86_64 and ARM64, one universal for macOS) and attaches them to a release when a `v*` tag is pushed. Create tags and releases only when the user asks.

- Linux: build on Ubuntu 22.04 (glibc 2.35), or the file won't load on older systems.
- macOS: both Rust targets, joined with `lipo`; `COPYFILE_DISABLE=1` when packing. Users may need `xattr -d com.apple.quarantine FILE`.
- Windows: run the script from Git Bash. A loaded file can't be replaced.
- A faster build for newer processors: same id and version, `-C target-cpu=x86-64-v3`, and `"conditions": { "cpu": ["avx2", "fma"] }`.
- When packing by hand: uncompressed ustar, `manifest.json` first, the library second.

## 7. When it doesn't work

Look at Tools → Plugins first: it gives the reason. Then:

| Symptom | Check |
| --- | --- |
| Not listed | The file is directly in a folder that Help → About lists, and ends in `.oxp` |
| Listed, "not used" | Another folder's copy wins: the program's, then the user's, then the system's, whatever the version |
| "not a plugin" | A bare library, or `manifest.json` isn't the archive's first member |
| Can't be used | Another system's file, unmet `conditions` or `needs`, or a newer interface |
| Built, but no entry point | The `oxp` feature was off |
| Loads here, not elsewhere on Linux | glibc: `objdump -T plugin.so \| grep GLIBC_` |
| Withdrawn while running | It panicked: the footer has the message |
| Nothing changed after a rebuild | Restart, and check which copy is used |
| OxiGuitar won't start properly | `oxiguitar --safe-mode`, then disable the plugin |

## Before you say it is done

- `cargo test` passed, and you read the output.
- The README says what the plugin does, which OxiGuitar it needs, what it sends over the network, and where to report problems.
- The manifest's `manual` points to a real page, or is left out.
- You told the user which systems you didn't test.
