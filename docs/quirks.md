# Quirks of our stack and target systems

What has cost us time, or would cost you time, because of how a library, a tool or a system behaves. Read the section you are about to work in before you start. Checked for OxiGuitar 1.0 (24 Dec 2026): Slint 1.19.1, winit 0.30, cpal 0.18.2, plugin interface 3.3.

How to use it:

- Each entry says what happens, then what to do. "By design" marks our own rules, which look like quirks until you know the reason.
- A workaround in the code carries an `Upstream (CRATE VERSION):` comment beside it, and `python3 scripts/upstream-notes.py` lists the ones whose library has moved ([CONTRIBUTING.md](../CONTRIBUTING.md), "Comments in the code"). This page is the map; those comments are the detail.
- Found a new one? Add it here in the same pull request.

Writing a plugin? The [plugin guide](https://mateusrdp.github.io/oxiguitar/plugin-guide/) explains the interface, and `.claude/skills/oxiguitar-plugin/SKILL.md` is a condensed version for coding agents.

## The ones that bite most

| Symptom | Cause | Section |
| --- | --- | --- |
| "expected `Host`, found `Host`" | Two tags of the SDK in one tree | [Cargo](#cargo-and-dependencies) |
| The plugin builds but doesn't load on another Linux | It needs a newer glibc | [Linux](#linux) |
| Clicks in the sound | Allocation, lock or system call on the audio thread | [Audio](#audio) |
| A Linux audio build fails without ALSA's headers, although it uses PipeWire | cpal always builds its ALSA host | [Audio](#audio) |
| A `.slint` file is refused in the app but fine in your editor | It uses something newer than OxiGuitar's Slint | [Slint](#slint) |
| A new plugin version changes nothing | Another folder's copy wins, or the app wasn't restarted | [Plugins](#the-plugin-interface) |
| Windows ARM64 gets x86_64 files in CI | Git's bash is emulated there | [Windows](#windows) |
| CI waits for an hour, then a job is "cancelled" with no steps | No macOS runner was free | [CI](#github-actions-and-releases) |

## The plugin interface

- **Never load a plugin for its description.** The host reads every manifest at start without running any code. Anything the app must know before first use belongs in `manifest.json`.
- **The manifest is in two places**: the archive's first member and a section of the library. They must be identical. `export_plugin!` and `build-oxp.sh` see to it; a hand-packed file with an edited manifest is refused.
- **The archive's order matters**: `manifest.json`, then `plugin.so`, `plugin.dll` or `plugin.dylib`, then `ui/` and `assets/`. It is an uncompressed tar, ustar or GNU; our scripts pass `--format=ustar`.
- **The manifest's version must equal the crate's.** `cargo test` fails otherwise.
- **An unknown manifest key** fails `cargo test` but is ignored by the app. A new key therefore needs an SDK that knows it.
- **One copy per plugin id, chosen by folder, not by version**: the program's own folder, then the user's, then the system's. In one folder the higher version wins. A newer file in the user's folder does not replace the copy inside a portable zip, the AppImage or the macOS app.
- **Plugins are never unloaded.** After a rebuild, copy the file and restart OxiGuitar.
- **Windows section names hold eight characters**, so the manifest's section is `oxgmanif` there, not `oxg_manifest`.
- **Messages are numbered by their place in the enum** (postcard). New ones go at the end; reordering or adding a field breaks every plugin. `message_numbers_are_frozen` guards it. postcard 2 would be a new major interface version, not a dependency bump.
- **`panic = "abort"` closes OxiGuitar** when a plugin panics. Keep `unwind`: the host then withdraws the plugin and carries on.
- **`unsafe_code` is `deny`, not `forbid`**, in a plugin: `export_plugin!` has to allow it on two attributes.
- **Any call may come from any thread, several at once.** Don't hold a lock while calling the host.
- **A tool can't run another tool from inside its own `run`**: the core runs one at a time and refuses. Ask from a thread of your own.
- **`Level::Info` messages don't show in the footer.** Use a tool's returned sentence, a warning or an error.
- **Signatures have no fallback.** The first plugin, in folder order, whose signature matches gets the file. `xml_root` sees an element's name, never its attributes, so versions told apart by an attribute can't be separated.
- **A plugin's track settings aren't in the score** it receives. Read them with `Host::track_settings` and write them with `Host::set_track_settings_of`.
- **Data on a note doesn't mark its beat.** A performer that reads notes' data needs `performs_every_beat`.
- **A `follows_score` effect is on every track of its class**, whether or not the track has marks for it. Make it cheap when idle.
- **There is no `ScoreClosed` when one score replaces another**, only `ScoreOpened`: the window holds one score at a time.
- **An audio export sends no playback events** and stops the song first. A plugin that sounds live only (MIDI out) can tell the two apart from the events alone.
- **A palette or toolbar button takes a Bravura (SMuFL) symbol or up to five characters**, not an image.

## Slint

- **Plugins' `.slint` files run in the interpreter, at the app's version.** Write for Slint 1.19 whatever your editor has. `oxiguitar_plugin_test::compile_ui_file` catches it in `cargo test`.
- **The interpreter sets only exported globals.** Dark Interface never reached plugins' widgets until the host compiled each file together with an export of the style's `Palette`. Plugins need do nothing; anyone embedding the interpreter elsewhere will meet this again.
- **Struct fields come back unordered** from the interpreter. Never rely on their order.
- **`ComponentContainer` is experimental** and needs `SLINT_ENABLE_EXPERIMENTAL_FEATURES=component-container`, set in `.cargo/config.toml`. Building the app from outside the workspace loses that setting.
- **Exact pins (`=1.19.1`)**: we use `i-slint-*` crates, which promise nothing between versions. Move all of them together.
- **`ComboBox` takes no typing.** `bar_dialog.slint` has our `EditCombo`.
- **A menu taller than the screen doesn't scroll.** Split long menus into submenus.
- **Images at fractional positions blend at the edges**, which shows as lines between tiles. Round to physical pixels (`1phx`).
- **No call changes a window's scale while it runs.** Interface zoom sends winit's `ScaleFactorChanged` and `Resized` instead (`window_events.rs`).
- **A property that is only read makes a frame.** Slint draws again when a property that a binding read has changed, also when the binding's result is the same. Where a frame costs something (eInk), put the condition that rules it out first: `!still && touch.pressed` never reads `pressed` on such a screen.
- **A window that is shown keeps itself alive.** In a test, `hide()` it at the end, or its animations go on in the next test on the same thread, where `has_active_animations` counts them.
- **A window on Wayland is made late.** Wait for `winit_window()`, a future, not for a delay.
- **The Track tab is about 230 px wide.** No fixed widths and no caption beside a combo box in a track section.
- **Two fingers count as a tap.** When a second finger lands, Slint releases the first where it is, and after a pinch it presses and releases with the finger that is left: a `TouchArea` under them is clicked. That release also carries the second finger's number, so a press that a `Flickable` holds back for 100 ms isn't ended by it: if the fingers land together and rest, the press goes through to the `TouchArea`, which then keeps the whole pinch. A backend of ours first sends `PointerExited` and a release of the first finger outside the window (`oxiguitar-mobile`'s `touch.rs`). A test of a pinch needs a rest of over 100 ms between landing and moving.
- **Windows can be tested without a screen**: `i-slint-backend-testing`, at Slint's exact version, finds elements by their accessible label when the `.slint` files are compiled `with_debug_info`. Its event loop starts once per process, so tests share one thread for it.
- **A plugin's callback never runs on the UI thread**, but its `.slint` file does: a heavy binding there slows the whole window.

## Windowing (winit)

- **No file drops on Wayland** ([ADR 0006](adr/0006-wayland-file-drops.md)) and **no "open document" events on macOS** ([ADR 0007](adr/0007-macos-open-document-events.md)). Both gaps are accepted for good: closing them needs `unsafe` and, for the first, polling. Don't start on them again.
- **Two Linux builds, chosen when building** ([ADR 0009](adr/0009-wayland-first.md)). Features `wayland` and `x11` together don't compile, by design. Use a separate `--target-dir` for the X11 build or the two rebuild each other.
- **Never read `WAYLAND_DISPLAY`, `DISPLAY` or `XDG_SESSION_TYPE`** in our Rust code ([ADR 0011](adr/0011-no-environment-checks.md)); `scripts/check-display-crates.sh` fails CI. `x11rb` in the Wayland build's tree is Slint's and is fine.
- **File dialogs (rfd) use the XDG portal**, with no GTK fallback: a session without D-Bus and a portal has no dialogs. They block, so they run off the UI thread, except on macOS, where they must run on it.

## Audio

### The audio thread (all systems)

- **No allocation, lock, wait or system call** in a callback, `Renderer::render` or `Processor::process`. The contract suite counts allocations and, on Linux, system calls. It can't see an uncontended lock, so passing the suite doesn't prove there is none.
- **Don't set a `#[global_allocator]`** in a plugin: the SDK installs its own to count.
- **Touch loaded samples' memory before playback.** Memory that is only mapped faults on the audio thread the first time it is read.
- **Ramp every change of a level or a filter** over a few milliseconds, or it clicks.
- **The rate isn't always 48 kHz.** We ask for 48 kHz and take the device's own when refused. Use the rate given to `prepare`.

### cpal

- **On Linux cpal always builds its ALSA host**, whatever features you choose: `libasound2-dev` (Fedora: `alsa-lib-devel`) is needed even for PipeWire, PulseAudio or JACK.
- **The delay to the speaker may be 0** when a host reports none; the cursor then runs one buffer early.
- **cpal converts no output samples.** `oxiguitar-audio-cpal` converts `f32` to 16- and 32-bit integers itself and refuses other formats.
- **A stream may have to stay on the thread that made it.** Ours live on one thread that sleeps until asked.
- **Every output plugin must use the same tag of the SDK and of `oxiguitar-audio-cpal`, and the same cpal.** Move the audio layer first, then the four plugins.
- **An output that has just opened has no clock.** `Control::heard` is `None` until the first callback. Who sets a timer by it, rather than asking on every frame, has to take the time playing starts from.

### ALSA

- **A device can belong to one program at a time.** cpal's documentation warns that a sound server may hold ALSA's `default`, so that opening it fails as busy; the bridge devices `pipewire` and `pulse` go through the server.
- **The default buffer varies widely** between machines, and a very deep one makes the reported position run ahead of the sound (cpal's documentation). We use the device's default and don't set a size.
- **Without a sound card**, `pcm.!default { type null }` in `~/.asoundrc` lets `oxiguitar-cli play` run, but the app's playback doesn't start on it. Test playback logic with the test plugin's `fake` device.

### PipeWire

- **Building needs `libpipewire-0.3-dev` and `libclang-dev`** (bindgen), beside ALSA's headers.
- **Its headers don't build on Ubuntu 22.04.** The plugin is built on 24.04 and so needs glibc 2.39, while everything else needs 2.35. That is why the AppImage, built on 22.04, plays through ALSA.
- **In the Flatpak** it needs `--filesystem=xdg-run/pipewire-0:ro`.

### PulseAudio

- **We ship no PulseAudio plugin.** On a PulseAudio desktop the ALSA plugin plays through the server's ALSA bridge. cpal 0.18 has a `pulseaudio` feature, untested by us; a plugin over `oxiguitar-audio-cpal` is the way to try it. cpal's documentation asks for `libpulse-dev`.
- **The Flatpak's `--socket=pulseaudio` is for the ALSA plugin**, whose library plays through the sound server there. Removing it silences ALSA. It is also what makes `/dev/snd` visible in the sandbox.

### WASAPI and Core Audio

- **WASAPI is shared mode only**, through Windows' mixer. There is no exclusive mode and no ASIO; cpal's ASIO needs the vendor's SDK and LLVM.
- **cpal 0.18's Core Audio host lists macOS 14.2 as its minimum.**
- **CI has no sound hardware.** Both are tested by machine only, so ask someone with the system to listen before you call a change done.

### Synthesis and amp models

- **rustysynth reads only SoundFont 2.** SF3 (Ogg Vorbis samples) and DLS are converted first. It ignores modulators, and its velocity is an amplitude, (v/127)², so scale levels through expression.
- **General MIDI has no palm-muted guitar**, so sound sets have none. The damping is ours (`palm.rs`).
- **NeuralAmpModeler-rs has no fallback for old processors**: it needs x86-64-v3 or aarch64 and doesn't build for Intel Macs. Those use nam-rs, at a cost of 20 to 40 % of a core per amp track. Its build script stops without `-C target-cpu=x86-64-v3`, so `--all-features` can't include it on plain x86_64.

## Cargo and dependencies

- **SDK crates are pinned by tag, never by commit**, and one tag per tree. Two tags give two copies of every type.
- **A plain `cargo update` undoes our holds.** `Cargo.lock` keeps some crates back to avoid a second copy (flate2, swash, polling, async-signal, jni and nix in the app; jni in the audio plugins; generator in the NAM plugin). The reasons and the `--precise` commands are in each `Cargo.toml`.
- **Changing a tag** needs `cargo update -p` for that crate only, in every lock file, `fuzz/` included.
- **cargo-deny refuses an unlisted git source**: each new one goes in `deny.toml`'s `allow-git`.
- **A new advisory or a yanked crate turns every repository red at once**, with no change of ours. Update that crate everywhere, with a Security line in each CHANGELOG.
- **Dependabot reads our tags against the SDK crates' own version** (3.3.0, not 1.0.0) and proposes nonsense. Its configuration ignores `oxiguitar-*`.
- **The SDK's crates are at 3.3.0** because they follow the interface, not the program.
- **Libraries are used exactly as released**, by design: no forks, no `[patch]`, no vendored copies, and no plan that waits for upstream.
- **`object` needs its `unaligned` feature**, or it rejects real Mach-O files.
- **`object::File::parse` reads the whole symbol table.** Reading thirty manifests that way blew the start-up budget; `oxp.rs` reads headers only.
- **The model's arithmetic panics on overflow.** Readers of untrusted files use the `checked_*` methods.
- **An older Rust**: `--ignore-rust-version` covers one cargo command but not the nested builds of the contract suite and the template check.

## Linux

- **glibc decides where a file loads.** Build on the oldest system you support: Ubuntu 22.04 gives 2.35. The `.deb` and `.rpm` packages of the app need 2.39.
- **Building the app** needs `libfontconfig1-dev`, `libxkbcommon-dev` and `libwayland-dev`. Building a plugin without audio needs none of them.
- **Debian's lintian** complains about package description lines over 80 characters. CI takes it from testing: sid's can't always be installed (30 Dec 2026, half way through a change of OpenSSL, `libnet-ssleay-perl` needed a `perl-openssl-abi-3` that was gone).
- **RPM versions can't hold a hyphen**: `1.2.0-rc.1` becomes `1.2.0~rc.1`.

### Flatpak

- **The sandbox has no network and doesn't see the system's sound sets.** It plays nothing until the user adds a set to `~/.var/app/io.github.mateusrdp.OxiGuitar/data/oxiguitar/soundfonts`. A plugin that needs the network must say so in its manual (`flatpak override --share=network`).
- **Plugins are extensions**, merged into one folder as symbolic links.
- **appstreamcli refused our scalable SVG icon** as an unrecognised format, so the Flatpak ships PNGs.
- **A `.flatpakrepo` can't name the repository of the runtime.** Tell users to add Flathub first.
- **On Ubuntu 24.04 runners** AppArmor blocks unprivileged user namespaces: `sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0`, and run under `dbus-run-session --`.

### AppImage

- **`gh-releases-zsync` with `latest` skips pre-releases**; `latest-all` includes them. Ours follows stable releases.
- **It carries both display builds**; its `AppRun` chooses. That choice belongs to the launcher, not the app.

## Android

Found by the spike and the app ([design/android.md](design/android.md)).

- **cpal's AAudio host panics in a library Android didn't start** ("android context was not initialized"): it reads the Java context from a static that only the app's own library has filled. Link the output into the app.
- **Closing with Back keeps the process**, and `android_main` runs again in it. What may start once per process (the plugin host) must be kept in a static.
- **The system's bars are drawn over the window** since Android 15, and android-activity's `content_rect` doesn't leave them out. Ask Java's `WindowInsets`.
- **Slint hides `slint::platform::femtovg_renderer` on Android.** The renderer's own crate, `i-slint-renderer-femtovg`, works there.
- **Native methods are only found in libraries Java loaded.** `NativeActivity` loads the app's library by itself, so its subclass also needs `System.loadLibrary`.
- **Back is no longer a key** for apps that target Android 16: neither the native code nor `onBackPressed` hears it. Register an `OnBackInvokedCallback` while something is open that Back should close, and only then.
- **`onStop` can come seconds after the app is left** (seen on Android 16). What must happen at once, such as silence, belongs in `onPause`.
- **The app's data folder is behind a link** (`/data/user/0/…` is `/data/data/…`). Compare paths only after `canonicalize`.
- **An app that hands a file over gives no lasting right to read it**; the document picker does. `takePersistableUriPermission` throws for the first.
- **AAudio ends the stream when headphones come or go.** Open another. When they go, `ACTION_AUDIO_BECOMING_NOISY` comes first, in time to stop before the speaker plays.
- **Android gives the moves since the last frame as one**, with the earlier ones as its history. Slint needs a second move to see a pinch, so on a slow phone a quick one is lost unless the history is passed on.
- **A stalled emulator loses touches written to its screen's device** and only tells where the fingers end. Try again, and test the gesture itself in a window without a screen.
- **The picker for a new file wants the type that belongs to the name's extension** (`MimeTypeMap`), and `application/octet-stream` only where Android knows none. With any other it takes `song.mid` for a name without an extension: beside a file of that name it makes `song.mid (1)`.
- **Android can end the app while a picker is in front.** What was picked then comes to `onActivityResult` of the next process, which knows nothing: keep what it needs in a file.
- **Writing over a picked file may leave the end of the old one**: `"w"` doesn't cut it on every provider. Open it with `"wt"`, or `"rwt"` where that is refused.
- **Emulators run ARM apps from Android 11 on**: the x86_64 `google_apis` images list `arm64-v8a` and translate it, the 16 KB one of Android 16 too. So CI can try the very APK that is released. The images before translate nothing.
- **Signing an APK again puts the new key in place of the old one**, so it can be built with a debug key and signed elsewhere, where the real key is.
- **A path of the build ends up in the Rust library**, so two folders give two APKs. The plugins, the Java code and the resources come out the same with the same tools.
- **The window's size can come late**: `ANativeWindow_getWidth` may still give the old size when Android says that the window was resized, and no event follows. Compare it again after each frame. Seen on Android 8, in one turn of ten.
- **`wm size` and a turn at the same moment** can leave Android 8 with a crop of the part both shapes have. Wait between the two.
- **`/proc/uptime` can't be read by apps**, and Android's log is where the standard error goes (tag `RustStdoutStderr`).

## Windows

- **A loaded library can't be replaced or deleted, but it can be renamed.** Updating a plugin in use renames the old file aside. Tests must not rebuild a plugin file they have loaded.
- **On ARM64, Git's bash is emulated** and `uname -m` says `x86_64`. Take the processor from `rustc -vV` (`host:`).
- **Python prints `\r\n`** and is often `python`, not `python3`. Strip `\r` before using its output in bash.
- **Nothing is signed**, so SmartScreen warns the first time.
- **Installers are per user** (`%APPDATA%\OxiGuitar\plugins`) and need no administrator.

## macOS

- **A file for macOS is universal**: build both processors and join them with `lipo`. Processor-specific code needs `cfg(target_arch)`, and each half is compiled with its own dependencies.
- **Set `COPYFILE_DISABLE=1` when packing**, or `tar` adds `._` files to the archive.
- **A plugin downloaded with a browser may be quarantined** and refused until the user runs `xattr -d com.apple.quarantine FILE`. A plugin installed by our `.pkg` isn't.
- **We pay for no Apple certificate**, so nothing is notarised. Apple Silicon runs nothing unsigned, so the app is signed ad hoc.
- **Windows and dialogs live on the main thread only.** A plugin can't run a toolkit of its own there, one reason plugins hand over `.slint` files ([ADR 0013](adr/0013-plugin-ui-in-interpreted-slint.md)).

## Tests

- **A system loads a library file once per process.** Build a plugin file once per test program: one contract test per crate.
- **Never name a test module `windows`, `linux`, `macos`, `x86_64` or `aarch64`.** On the manual's Features page `linux:` means "runs only there", so `windows::tests::x` is misread.
- **`OXIGUITAR_BLESS=1` rewrites every reference picture** with your machine's pixels. Keep only those that should change.
- **The core's tests need released plugins**: `scripts/released-plugins.sh` downloads them; set `OXIGUITAR_PLUGINS_DIR` to the folder it prints.
- **Use a throwaway home**: `OXIGUITAR_HOME=/tmp/og` holds settings and plugins, so a mistake can't touch yours.
- **`oxiguitar-cli events` doesn't run performers**; `play --wav` and `export` do. `export` keeps an existing file, so delete it first.
- **Headless windows** stack at (0, 0) without a window manager. `scripts/package/in-wayland.sh` runs a command under Weston.

## GitHub Actions and releases

- **Start as many releases as you like**: the Release button makes them take turns, OxiGuitar in one lane and every other repository in another, so they use two Macs at most.
- **GitHub cancels a job that got no runner in 15 minutes**, with zero steps and the note "not acquired by Runner". `timeout-minutes` doesn't count that wait, so nothing makes it longer. `retry.yml` runs such a job again, up to ten attempts.
- **`failure()` doesn't see a job that never got a runner**, so a later job with `!failure()` still runs, and then fails because a file is missing. Ask for `needs.JOB.result == 'success'` instead.
- **Pull requests are tested on Linux only**, so a fault of Windows, macOS or a package shows in the Release button's pre-flight ([What CI tests](../CONTRIBUTING.md#what-ci-tests)). Ask for a system earlier with a label or Run workflow. A new job that needs a Mac takes `macos` as its concurrency group, with `queue: max`.
- **A release that stopped half way is resumed** by running it again with the same version. Don't merge into that repository meanwhile.
- **`releases/latest` skips pre-releases and drafts**, and answers 404 when there is nothing else.
- **GitHub's API allows 60 requests an hour from one address without a token**, and CI's runners share addresses. Pass `GH_TOKEN` in any step that asks it.
- **`grep -q` at the end of a pipe under `set -o pipefail`** fails at random: it exits at the first match and the writer gets SIGPIPE. Read the output into a variable first, or use a here-string.
- **Packaging workflows are called `@main`**, so a fix there counts only after it reaches `oxiguitar-packages`' `main`.
- **Ubuntu's mirrors stall.** `scripts/apt-install.sh` watches the download and changes mirror; use it instead of plain `apt-get`.
