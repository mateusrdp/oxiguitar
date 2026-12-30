# Changelog

All notable changes to OxiGuitar. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.3] - 2026-12-30

### Security

- **zbus 5.19.2 and zvariant 5.15.2** (RUSTSEC-2026-0740, RUSTSEC-2026-0741): one message could cut a program off from D-Bus or use up its memory. The Linux builds use D-Bus for file dialogs and screen readers.

## [1.0.2] - 2026-12-29

### Added

- **alphaTex files** open and save through a new plugin, [oxiguitar-alphatex](https://github.com/mateusrdp/oxiguitar-alphatex): the text format of [alphaTab](https://alphatab.net), by Daniel Kuschny and contributors. It also adds **Copy as alphaTex** to the page's right-click menu: the selected bars, as text to paste into a note. The `.deb` and `.rpm` suggest it beside the other format plugins.
- **ABC files** open and save through a new plugin, [oxiguitar-abc](https://github.com/mateusrdp/oxiguitar-abc): the notation folk tunes are shared in, by Chris Walshaw. When a file is a songbook, it asks which song to open. It also adds **Copy as ABC** to the page's right-click menu, for bars or single beats. The `.deb` and `.rpm` suggest it, so apt and dnf offer it once its first release is out.

### Changed

- **Pull requests and pushes are tested on Linux only**, with at most a `.deb` ([CONTRIBUTING.md](CONTRIBUTING.md#what-ci-tests)), and not at all for documents or for files that passed already. The label `skip-tests` leaves the lints only; `test-windows` and `test-macos` add a system. The test builds of `develop` are for Linux x86_64. Windows, macOS and every package are tried before each release, by the Release button's pre-flight, or when a workflow is started by hand for them.
- **A CI job GitHub had no machine for is run again by itself**, up to ten attempts. One that ran and failed is not.
- **`scripts/new-repo.sh` gives a new repository the same CI**: Linux on pull requests, every system before a release, and `retry.yml`.
- The Track tab's **Notes, lowest first** field is now captioned **Notes**. The order is unchanged.

### Fixed

- **OxiGuitar closes while a plugin's window is open and its plugin waits for the answer.** It stayed in memory, without a window. Every plugin window still open when OxiGuitar quits is now closed and its plugin told.
- **A plugin's window opened while OxiGuitar starts is in front of OxiGuitar's own**, not behind it: the question a format plugin asks about a file opened from the file manager, for example.

## [1.0.1] - 2026-12-29

### Added

- **A skill for writing plugins with a coding agent** (`.claude/skills/oxiguitar-plugin`), read by Claude and OpenCode: choosing the contribution, the template, the rules of the interface, testing, packaging and what to check when a plugin doesn't load.
- **[docs/quirks.md](docs/quirks.md)**: what costs time in our stack and on each target system (the plugin interface, Slint, winit, cpal, ALSA, PipeWire, PulseAudio, WASAPI, Core Audio, Cargo, Linux, Flatpak, Windows, macOS, tests and releases), and what to do about it.
- **OxiGuitar installs with Homebrew on macOS again**, from the tap [homebrew-oxiguitar](https://github.com/mateusrdp/homebrew-oxiguitar): the app, with the Guitar Pro, MIDI and Core Audio plugins, and every other macOS plugin as a cask of its own. Publishing a release tells the tap, which updates its casks. The release page says so too. The `.dmg` and the `.pkg` installers stay, and are the better choice on Intel Macs, which Homebrew no longer supports.
- **TabIt files** open and save through a new plugin, [oxiguitar-tabit](https://github.com/mateusrdp/oxiguitar-tabit): the `.tbt` files of TabIt, a Windows tablature editor of the 2000s. The `.deb` and `.rpm` suggest it beside the other format plugins, so apt and dnf offer it once its first release is out.
- **Your own tunings** (#447): name any tuning on the Track tab (Pattern, Other, then **Save as**) and it is in the Pattern list for every track and song. They are kept in `settings.json`, under `tunings`.

### Fixed

- **Pattern, Other on the Track tab shows the notes to type** (#447). On a track whose tuning has a name, such as E Standard, it did nothing. Notes that can't be used now stay in their field beside the reason, and the keyboard stays where it is when a tuning is applied.
- **`ci-success` no longer passes when a job never ran**: GitHub calls a job that got no runner `abandoned`, and the check looked only for `failure` and `cancelled`. `scripts/new-repo.sh` writes the same check into new repositories.
- The plugin guide no longer says that instruments, tools and score edits are still to come, or gives old interface versions as examples.

### Security

- **zbus 5.19.1** (RUSTSEC-2026-0724): a message with an unknown header field could cut a program off from D-Bus, which the Linux builds use for file dialogs and screen readers.
- **field-offset 0.3.8**: the version we used was yanked from crates.io.

## [1.0.0] - 2026-12-24

The first public, stable release. OxiGuitar 1.0 and its official plugins at 1.0.0 are the baseline everything later builds on; the versions before them were for testers and aren't supported.

### Changed

- **The plugin guide describes one interface, 3.3**, OxiGuitar 1.0's. Its messages and entry point are those of 0.29.
- **AppImage update tools follow stable releases** (`latest`), no longer pre-releases.

### Removed

- The special message for plugin files that aren't archives, and the guide's history of earlier interfaces.

## [0.29.4] - 2026-12-20

### Added

- **Choose which instrument plays each track** (#424). When more than one installed instrument plugin can play a track, the Track tab shows **Played by** to pick one, for example a SoundFont player for the drums and a plugin that sends the guitars to another program. A track you never set plays on the first one, as before. The choice is kept beside the score, in `FILE.oxg`. If that plugin isn't installed where the file is opened, the track plays on the first one and the footer says so, and editing the track there keeps the choice for the computer that has it. Plugins and the command line can set it too, with the `track` tool's `played_by` option.

### Changed

- **Slint 1.19.1** (from 1.19.0): its fixes for two-way bindings to model fields named with `_` (plugin windows use them), femtovg text drawn a pixel off, and a software-renderer panic on tall clips. Cargo.lock holds swash, polling, async-signal and jni at their previous versions, which keeps skrifa, windows-sys and windows-link to the copies they had (recorded in Cargo.toml).
- **The plugin guide and its template build for the newest SDK** (v0.29.3, interface 3.3): the template asks for 3.3 and drops serde_json, which the SDK already hands it (`oxiguitar_plugin::serde_json`); the guide's pages no longer teach the SDK of v0.11.0 and interface 1.x.
- **Engraving allocates less**: a staff no longer collects its voices only to count them, and needless clones are gone from the editor, the plugin host's sidecar and the app.
- **Screenshots in the dark theme**, with the current window: the README's window, editing, amp, lyrics (in place of the light interface), drums and Export Audio pictures, and the manual's window, Player row, File and Tools menus, Plugins dialog and Track tab.
- **Playback events cost less while playing**: the cursor's beat is counted without building a list each frame, and the speed above which the clock counts as a jump is the Speed control's own top, so raising it can't flood plugins with jumps.

### Fixed

- **Plugins that listen to playback now hear it.** The plugin interface has always offered playback events (playing or stopped, the beat, the time), but the window never sent them. Now it does when playback starts, pauses or stops and on every new beat. An audio export sends none and no longer overlaps playback: starting one stops the song, and Play waits until it's done. Starting and stopping always reach a plugin, however slow it is to answer, and an export waits until plugins have heard the Stop. Jumps (a seek, a loop going round) and moves while stopped or paused are sent too; Play and a seek report the time the sound goes to straight away, not the clock's old place. That lets a plugin that only sounds live, such as one sending MIDI to another program, tell playback from an export and follow seeks.
- **The source package's `debian/control` recommends and suggests what the built packages do**: picking, vibrato, volume and wah suggested, picking no longer recommended.
- README's status names the current release, and CONTRIBUTING no longer asks to leave out the NAM plugin, which left the core in 0.12.
- **Plugins' windows, panels, Track-tab sections and export options follow Dark Interface.** OxiGuitar set the colour scheme on a global the plugins' files never export, so the setting never reached their widgets: some, such as the Volume section and the audio export's options, came out light in a dark window. Each plugin file is now compiled together with the style's palette, which the window's scheme then sets.

## [0.29.3] - 2026-12-12

### Added

- **The AppImage can be updated with AppImageUpdate** and similar tools, which download only what changed: it carries update information pointing at the newest release on GitHub (betas included), and each release has a `.zsync` file beside each AppImage. The AppImage catalog asked for it. OxiGuitar itself still never checks for updates.

### Security

- **serde 1.0.230 and owned_ttf_parser 0.25.3** (with ab_glyph 0.2.33, which needs it): the versions we used (serde 1.0.229, owned_ttf_parser 0.25.1) were yanked from crates.io.

## [0.29.2] - 2026-12-07

### Added

- **Power Tab files open through the new Power Tab plugin** (#384), a package of its own (`oxiguitar-powertab`, github.com/mateusrdp/oxiguitar-powertab), which reads the `.ptb` files of Power Tab Editor 1.0 to 1.7 that Ultimate Guitar and other sites host, and saves them. The `.deb` and `.rpm` suggest it beside the other format plugins; the core itself is unchanged.

### Changed

- **New trills go in thirty-seconds** (#385): a trill from the palette or its key now alternates twice as fast as before, so a quarter note trills eight times rather than four; the Note tab still sets sixteenths or sixty-fourths. A .gp file holds trills only in sixteenths, so saving a faster one there names it among what the file can't hold, as before. With oxiguitar-midi's next release, every hammer-on, pull-off and note of a trill or an ornament is struck again softly instead of bending the ringing note, so they no longer sound slid.
- **Every trill plays in thirty-seconds or faster** (#385). A trill written in sixteenths, such as every trill in a .gp file, now plays like a new trill rather than at half its speed; one written in sixty-fourths keeps its speed.

### Fixed

- **Folding an Inspector section no longer crashes OxiGuitar** (#408). A click on a heading of the Track, Bar or Note tab closed the app with "RefCell already borrowed".
- **The palette's Grace Note button shows a crossed eighth note** (#407), as grace notes are engraved, in place of a lone diagonal line.

### Security

- **serde_json 1.0.157** (RUSTSEC-2026-0649, RUSTSEC-2026-0650): a JSON value from untrusted input could overflow the stack, and a `RawValue` read from a map skipped validation.

## [0.29.0] - 2026-12-06

### Added

- **Plugins declare where their manual is** (oxiguitar-ai#29). A manifest's new `manual` key gives the web address of the plugin's manual, and plugins can ask OxiGuitar what is installed: OxiGuitar itself and every plugin in use, each with its version, description, homepage and manual (`Host::packages`). The AI assistant uses it to answer how to do things from the manuals. Plugin interface 3.3; the SDK crates are at 3.3.0.

## [0.28.0] - 2026-12-06

### Added

- **Settings > Viewer > Show bar numbers** (#378): **All**, **First of row** (as before, the default) or **None**. Saved in settings.json; PDFs follow it too.
- **Inspector sections fold** (#389). A click on a heading of the Track, Bar or Note tab, or on a plugin's section in the Track tab, folds it away or brings it back, as the palette's groups do. Which sections are folded is kept in settings.json.
- **Footer messages show when they came, and a button clears them** (#377). Every message starts with the local time it arrived (14:05:09), stamped by OxiGuitar for every sender, plugins included, so a stale instruction is easy to tell from a new one. The Clear button at the end of the footer's line, or beside the chevron when it is expanded, forgets them all.
- **The Track tab's Instrument list narrows as you type** (#381): click it, type "guitar", and only the guitars are left; Enter picks the first.
- **Time signatures by name, and C and cut C** (#380). The Bar tab's Time heading names the time signature as music theory does (Time - Common Time, Alla Breve, Simple Triple, Compound Duple, Quintuple). **Settings > Viewer > Show 4/4 as [common time] and 2/2 as [cut time] on Score / Tab** draws 4/4 and 2/2 as their symbols on the page and in PDFs, ticked for the score and the tablature on their own (C on one, 4/4 on the other) and kept in settings.json.

- **Bar fills and a colour wheel** (#382, #383). The Bar tab has a **Colours** section: **Line** colours the bar's lines and notes as before, and **Fill** tints the bar behind them, as lightly as a selection. Both open a colour wheel (hue around it, strength out from the centre, a brightness slider and Auto) in place of the seven fixed colours. **All tracks** puts a colour on every track; without it, on the caret's track only. Fills are saved in the `.oxg` file beside the score, as line colours are.

### Changed

- **The `.deb` and `.rpm` suggest the picking plugin instead of recommending it**: apt and dnf no longer install `oxiguitar-picking` with OxiGuitar. It is suggested beside `oxiguitar-vibrato` and `oxiguitar-volume`; the Guitar Pro, MIDI, ALSA and PipeWire plugins are still recommended.
- **The palette is cleaner** (#387). One tool each for grace notes, arpeggios, brushes, pick scrapes and ornaments, with the Note tab picking which (it gained Arpeggio, Pick scrape and Beaming rows). Legato is the hammer-on and pull-off: one arc over a run of legato notes, or, with View > Settings > Viewer > Distinguish hammer-ons and pull-offs, one arc each way with its H or P. The voices are picked by their boxes in the Player row, Multivoice and Design Mode are ticks in the Edit menu, and Lyrics is under Notation. Gone from the palette, keys kept: Lower and Raise by a Semitone, Multiple Ties, Change Accidental, the slides in and out, Hammer-on/Pull-off, the second Chords button and the four beaming tools. Let Ring has a dashed arrow for its icon.

- **Vibrato and fades leave the palette for their plugins** (#379, #388). The four vibrato tools and Fade-in, Fade-out and Volume Swell are gone from the palette and from the `palette` automation tool: the vibrato plugin's Vibrato and Wide Vibrato and the volume plugin's Fade In, Fade Out and Volume Swell take their place. Files, the page, playback without the plugins, the keys (V, Ctrl + Alt + W, <) and the Note tab still handle every kind. The `.deb` and `.rpm` suggest `oxiguitar-vibrato` and `oxiguitar-volume`.
- **Alt + Up and Down skip strings the beat already uses** (#386). A note moves to the nearest string in that direction that is free and can play its pitch, so two melodic lines can cross. It used to stop at a used neighbour.
- **The bar's number, time signature and the caret's position share one box** in the Player row (#390), drawn like the Speed field and lined up with the voices' boxes.

### Fixed

- **A new trill alternates with the next note of the key** (#385), as a trill does, rather than the next fret up: from the Trill tool, its key (N) and the Note tab. E in C trills with F, in G with F sharp; at the last fret it goes to the note below. Trills already written keep their notes. The trill's own playback was right (each alternation sounds at the written speed); with a semitone it sounded out of tune.
- **A track's own bar colour no longer takes the track's colours off its other bars** (#382). Colouring one bar for the caret's track only used to clear every other bar of that track. A track's colours also undo, move with their bars when bars are inserted or deleted, and show together with the colours for every track (the track's own wins); before, the page showed one kind or the other, whichever was set last. The colours for every track are read back from the `.oxg` file too: they were saved but not read.

## [0.27.1] - 2026-12-02

### Fixed

- **A palm mute on one note of a chord mutes the whole chord when played** (oxiguitar-midi#51). The picking hand both strikes and mutes, so it can't mute one string of a strum. A chord with only its root marked used to play the other notes ringing free, so they drowned out the muted root. Every note a beat strikes now plays palm-muted when any of them is marked; a dead note stays dead, and a harmonic keeps its harmonic. The score is unchanged: Guitar Pro and the other formats keep the mark on the notes it was written on.

## [0.27.0] - 2026-12-01

### Added

- **Automation: every editing feature as a tool other plugins and the command line run** (oxiguitar-ai#26). New core tools `palette` (any palette item, put on or taken off exactly where asked: "palm-mute every open low E of the Rhythm track"), `song`, `track`, `bar`, `beat` and `note`, beside Transpose, Find Fingering, Fit Bars and Harmonize. Each runs the editor's own commands as one change Undo takes back, works on the caret and selection or on the tracks (by number or by name), bars, beats, voices, strings, frets and pitches its options name, and is described by a JSON Schema. Optional: nothing runs unless a plugin or the command line asks. `oxiguitar-cli tools` lists them with their schemas and `oxiguitar-cli run` runs one on a file.
- **Plugin interface 3.2: hidden tools** (oxiguitar-ai#26; the SDK crates are at 3.2.0). A plugin's tool marked `hidden` is an automation tool: other plugins and the command line run it with its options, and it shows in no menu, palette or toolbar. A plugin reads and sets its own settings of any track (`Host::track_settings`, `Host::set_track_settings_of`), as its Track-tab section does for the track shown, one change Undo takes back. The SDK's `automation` module names tracks and places as the core's tools do. Plugins built for 3.0 and 3.1 load as before.

## [0.26.2] - 2026-12-01

### Fixed

- **The toolbar is back on the left** (#368): only the Player row is centred.

## [0.26.1] - 2026-12-01

### Added

- **The score text** (#367): View → Settings… → Viewer lists the Song tab's fields and the section names. A tickbox shows or hides each on the page (Notices and Instructions, new on the page, start hidden), and each has its own font (any installed font, or the bundled Noto Sans, which now comes in bold, italic and bold italic too), size, bold, italic, underline, alignment and colour. The screen and PDFs follow them; they are kept in settings.json under `page_text`.

### Changed

- **The Settings dialog has a tab for each part of OxiGuitar** (#367): Viewer, Editor and Player.
- **Output moved from the toolbar to View → Settings… → Player** (#367).
- **The toolbar and the Player row are centred, Play is green and Pause red** (#368).
- **The caret's bar is shown in the Player row** (#368): its number and time signature, each voice's beats against the signature in a green box when full and a red one when short or too long, the caret's voice outlined, and where the caret is. The Bar tab keeps the bar's settings.

### Documentation

- **The drum kits** (oxiguitar-midi#46): the player design records Mateus's decision to offer SM Drums, Naked Drums and the MuldjordKit together, SM Drums installed by default, with each kit's measured memory, and the Sound Sets window's level per row.
- **The NAM plugin's second build is for Windows too** (oxiguitar-nam#36): the player and plugin designs say that NeuralAmpModeler-rs 4.0 plays on Windows (ARM64 always, x86_64 through `nam-x86-64-v3.oxp`, as on Linux), and that nam-rs stays for Intel Macs and x86_64 processors without the x86-64-v3 level. The host needed no change: it already picks the build needing more processor features on any system.

## [0.26.0] - 2026-11-30

### Added

- **Plugin interface 3.1: how a note is struck** (#364; the SDK crates are at 3.1.0). Instruments hear each note's stroke direction, right-hand finger, and whether the stroke kept its direction on a ringing string (restrike) or onto another string (glide), as new bits of a note's flags. The timeline sets what the score writes: pick strokes, brush directions, right-hand fingers, tremolo picking alternating from the written stroke, a rasgueado's strokes and chord diagrams' strums. `oxiguitar-cli events` prints them. A performing plugin can ask for every beat of a track (`performs_every_beat` in its manifest), to know where each note falls in its bar. Plugins built for 3.0 still load and play as before.

### Changed

- **The pick strokes and right-hand fingering moved to the picking plugin** (#364): Downward and Upward Pickstroke and Right-Hand Fingering are no longer the core palette's; oxiguitar-picking puts the pick strokes and one button for each of p, i, m and a there, and plays them. Shift + D, Shift + U and the Note tab still write pick strokes and fingers, and the page still draws them.
- The .deb and .rpm recommend `oxiguitar-picking` (#364).

### Fixed

- A performing plugin's new settings (such as the picking plugin's calibration) are heard at the next Play: the song is played again and its instruments prepared again, as for an instrument's or an effect's settings. They waited for the next edit.

## [0.25.2] - 2026-11-30

### Fixed

- The plugin contract's real-time check waits the whole limit before it calls a render stuck; it could give up a fraction of a millisecond early (poll(2) counts whole milliseconds), which failed `renders_that_never_end_are_stuck` on an ARM64 runner.

### Changed

- **Fewer words in the sidebar** (#353). The Track, Bar, Note and Song tabs, and the Tracks area, are empty until a score is open (no "Open a file or start a new one" text). The Bar tab drops "Beats are quarter notes" and each voice's count of notes and rests, says "Caret: 2" for where the caret's beat starts, "BPM" for the tempo, and "Bars 3–6" alone for a selection. The Note tab's whammy bar is "Whammy" with its curve's row just after it. The Track tab says "If strings change" (Keep pitches, Keep frets), "Six strings only" and "No strings". The Song tab's Structure says nothing when there are no sections.
- **The Track, Bar and Note tabs, second pass** (#353). Track: "Play chords"; the tuning's notes first under Tuning; **Chords** lists every track, the track itself meaning none (was "Show chords from" with "(none)"); "On change". Bar: no "Bar Colour" caption; the segno, double segno, coda, double coda and the double bar line are their symbols; "Alt. ending"; Repeats' **Opens** and **Closes**. Note: the heading is "Note" (no string and fret), a beat's value is a number ("Beat · 16th"), "Tapping" for left-hand tapping.
- **Directions read with their signs, on the page and in the Bar tab** (#353): "Da" and the segno for D.S. ("Da 𝄋 al 𝄌", "Da 𝄋𝄋 al Fine"), the coda or double coda for "al Coda" ("D.C. al 𝄌"), and "Al" and the coda for To Coda. D.C. stays "D.C." (it has no sign). One reading, `Direction::reading`, serves both.
- **The palette only holds buttons that engrave or open a dialog** (#353): Rhythmic Interpretation, Alternate Endings, Directions and Section, which only showed the Bar tab, are gone; their keys (Ctrl + /, D, Shift + Insert) still show it.
- **Tablature on, standard notation off, by default** (#353): a fretted track opens showing its tab alone, whatever the file shows; every other track shows standard notation. The clef button adds standard notation above the tab.

## [0.25.1] - 2026-11-30

### Fixed

- A plugin's panel fills its area and follows it as the window or the area is resized; it was only as large as its component's preferred size (oxiguitar-ai#19, where the AI chat was as narrow as its New Chat button).

### Changed

- The plugin guide's versions page says interface 3.0 came with OxiGuitar 0.25 and is the one to build for, where it still said the release was to come.

## [0.25.0] - 2026-11-29

### Changed

- **Plugin interface 3.0** (#358, [ADR 0016](docs/adr/0016-interface-3.md); the SDK crates are at 3.0.0): one version of every message, type and table, with nothing kept for older plugins. The score version 2 is the only score (`oxiguitar_plugin::score`), with plain fields where it had extension lists; one `Read`, `Write`, `Tool` (with options), `Notify` (with a link), `Score` (with its revision) and `Selection`; an effect that follows the score gets its beats in `PrepareEffect`. A track section is a view of place `track`, with `plays` and `does_not_play`. New messages are appended to their enums, so the numbers before them never change, and a plugin answers a request it doesn't know as unreadable. **Plugins built for interface 2 no longer load**, and Tools → Plugins says they need updating; every plugin is released again for 3.0. The plugin guide, the template and the versions page say so.
- What plugins kept in a score, in a `.oxg` file that OxiGuitar 0.24 wrote, is in interface 2's shape: OxiGuitar says another version wrote it and opens the score file without it.
- The Guitar Pro round trip of the editor's random edits checks that the plugin loses nothing, now that every plugin gets the whole score.

### Removed

- The score version 1 and `score2`'s extension lists (`ScoreExt`, `MasterBarExt`, `BarExt`, `BeatExt`, `NoteExt`, `TrackExt`); `Request::Read2`, `Write2`, `Tool2`, `Ui`, `PrepareFollowing`; `Answer::Read2`, `Ui`; `HostRequest::Score2`, `Notify2`; `Event::Selection2`; the SDK's `FormatReader2`, `FormatWriter2`, `Tool::run_with`, `Effect::prepare_following`, `Ui::source` and `Host::score2`.
- The manifest's `track_sections` and `replaces`, and the carry-over of a replaced plugin's settings, data folder and track settings.
- The host's checks of a plugin's minor version, and plugin tables shorter than the host's.

## [0.24.0] - 2026-11-29

### Changed

- **Plugin interface 2.0** (#346, [ADR 0015](docs/adr/0015-interface-2.md); the SDK crates are at 2.0.0): interface 1.16 without the plugin UI OxiGuitar drew itself. A plugin's UI is its own `.slint` file: windows, panels, Track-tab sections and an export's options. **Plugins built for interface 1 no longer load**, and Tools → Plugins says they need updating; every plugin is released again for 2.0. The plugin guide's pages, the template (its Statistics tab is now a panel in Slint) and the versions page say so.
- `scripts/released-plugins.sh` takes the latest release of each plugin whose files are built for this core's interface major version.

### Removed

- **The core's plugin tabs, dialogs and widgets** (#346): tabs and dialogs made of widget rows, the canvas, surfaces, links among widgets and Track-tab sections drawn from widgets, with their messages (`Request::Tab`, `TabEvent`, `TabClosed`, `TrackSection`, `TrackSectionEvent`; `HostRequest::Redraw`, `ShowTab`, `OpenDialog`), the manifest's `tabs`, and what interfaces 1.9 and 1.10 had retired. The window's tab thread, plugin dialog card and canvas drawing go with them.
- The fuzz target `plugin_tab`; `plugin_drawing` reads a plugin's drawings instead.
- `oxiguitar_display::wire::surface`, which only the removed surfaces used.

- `scripts/repack-plugins.py` and its step in `scripts/released-plugins.sh` (#347): every plugin is now released as an archive, so the core's tests and release builds take the releases as they are.

### Fixed

- **A plugin's drawing with a stroke of vanishing length** (a coordinate such as 10⁻⁴⁰) no longer trips tiny-skia's assertion in debug builds: the raster renderer takes coordinates nearer 0 than 10⁻³⁰ as 0. Found by the fuzz target `plugin_drawing`; the input is the seed `fixtures/plugin/vanishing-stroke.answer`. The contract suite's `check_with` checks only the checked plugin's views beside the plugins it needs.

## [0.23.0] - 2026-11-25

### Changed

- **Plugin files are archives** (#347, [ADR 0014](docs/adr/0014-plugin-files-are-tar-archives.md)). An `.oxp` file is now an uncompressed tar archive: `manifest.json` first, the plugin's library second (`plugin.so`, `plugin.dll` or `plugin.dylib`), then any files it ships (its `.slint` files, pictures, data). OxiGuitar reads only the manifest at start, and the first time a plugin is used it unpacks the file into `unpacked/` in the user's data folder and keeps it there, so later starts unpack nothing; a file that changes is unpacked again. Plugin files of the old format (the library alone) are refused, saying so. Links, absolute paths and `..` in an archive are refused.
- **Of several copies of a plugin, the one in the later folder is used, whatever the versions** (#347): the folder beside the program (portable zip, AppImage, macOS app) over the user's folder, the user's over the system's, so a user can go back to an older version or pick one. In one folder the higher version is still used, then the build for this processor.

### Added

- **Plugin interface 1.16** (#347; the SDK crates are at 1.16.0): the manifest's `ui` names a plugin's `.slint` file inside its plugin file, which OxiGuitar compiles from where it is unpacked, so it can import the plugin's other `.slint` files and use its pictures; `Host::own_files` is the folder the plugin's file was unpacked in. `oxiguitar_host::oxp::pack` packs a library and folders into a plugin file, and `oxiguitar_plugin_test::build` uses it; the template's `build-oxp.sh` packs with `tar`. The plugin guide's versions page says interface 1.15 came with 0.22.0.
- `scripts/test-all.py` 1.1.0 (the same file in every repository) packs a plugin repository's plugins as archives when the core it tests against reads them. Until every plugin repository releases archives, `scripts/released-plugins.sh` repacks the bare libraries of the releases it takes (`scripts/repack-plugins.py`).

## [0.22.0] - 2026-11-24

### Added

- **Plugins write their UI in Slint** (#346, plugin interface 1.15): a plugin hands over a `.slint` file, and OxiGuitar compiles it with Slint's interpreter and runs it with its own Slint, widgets, fonts and light or dark colours, so the core draws nothing of a plugin's and a plugin carries no widget code. The manifest's `views` place its components: a window of its own, a panel in one of the window's areas, a section of the Track tab, or an export's options. The plugin sets their properties and hears their callbacks (`Host::set_view`, `show_view`, `close_view`, `set_track_settings`; the SDK's `Ui`). Panels, track sections and export options use Slint's `ComponentContainer`, experimental in Slint 1.19. The contract suite compiles a plugin's file and checks its views. The plugin guide has a new page, "Your own UI in Slint", and ADR 0013 records the decision. The older widget tabs, dialogs and sections keep working for plugins built before 1.15.
- **Plugin interface 1.15: the plugin files** (#344). A plugin can ask for every plugin file OxiGuitar found, copies replaced by another included, with its folder's kind (the user's, the program's, the system's or one settings.json lists), its manifest's id, name, version and homepage, whether it is used and why not, and whether it is loaded, and for the user's plugin folder (`Host::plugin_files`). It is what a plugin that manages the others needs. The SDK crates are at 1.15.0. The plugin guide's versions page now says interface 1.14 came with 0.21.5.

## [0.21.9] - 2026-11-24

### Fixed

- **apt is stopped only when it is stuck, never for being slow** (24 Nov 2026: the v0.21.8 packages' AppImage job failed three times on a 185 kB/s mirror although each try had downloaded more). `scripts/apt-install.sh` watches the bytes in apt's download folders and stops apt only when they have not grown for 2 minutes (`APT_STALL_SECONDS`), then tries again on the next mirror, up to 5 times (`APT_TRIES`); while they grow, it lets apt finish however long that takes. Its steps' timeouts are 60 minutes, as a last resort. The script is the same file in every repository; `scripts/new-repo.sh` gives a new plugin repository its copy and a CI that uses it.

## [0.21.8] - 2026-11-24

### Changed

- **The menus are shorter** (#339): Edit keeps Undo, Redo, Select All and the clipboard, and the beat, bar and track commands are in a **Beat**, a **Bar** and a **Track** submenu. Chord, Text, Type Lyrics and Custom N-tuplet left Edit, as the palette has them (their keys work as before). **Transpose Selection…** and **Find Fingering for Selection** moved to Tools beside their whole-score versions. **View** is second last, before Help.
- **View → Settings…** is a new dialog for what you set once: Dark interface, Dark page and Paper size (it left File), Play the beat after each note edit, and, new, whether a session starts with the count-in and the metronome on. Each control applies at once and is remembered in settings.json.
- **The Song tab lists the score's sections** under "Structure"; a click puts the caret at the section's bar. It replaces Edit → Go to Section.
- **Help → Manual** opens the manual in your browser, first in the menu.
- The plugin guide says what a repository that builds on oxiguitar-audio-cpal must do: the same SDK tag and cpal version, `allow-git` in `deny.toml`, refreshing `Cargo.lock`, and the system libraries a Linux build needs.

## [0.21.7] - 2026-11-23

### Changed

- **The manual's introduction explains the ideas behind OxiGuitar** (tablature and notation, plugins, sound sets, the `.oxg` file), its pages on tracks, tools, saving and plugins have screenshots, and it has a Credits page. ARCHITECTURE.md says what the core can't do yet, what is left out on purpose and why, and where help is wanted. The README's status, links to the plugin manuals and credits are up to date, with a short glossary for newcomers. CREDITS.md lists the core's own dependencies (the plugins' libraries are credited in their repositories).
- **The side areas give way to the score when the window has no room** (a smaller window, a larger interface zoom): they keep the width or height they were dragged to while it fits, and the score keeps at least 160 px of width, where before the areas kept their size and the score could shrink to nothing.
- **Keyboard and Mouse and About stay inside the window**: they scroll what doesn't fit, and each column of keys is as wide as its text (measured, no longer estimated), so no line is cut off.
- **The code records its decisions and its libraries' gaps** (Mateus, 23 Nov 2026): CONTRIBUTING.md's new "Comments in the code" says what a comment is for (each file's `//!` overview with the decisions behind it and what depends on it; at the code only what isn't obvious), and code shaped by what a library does or lacks carries an `Upstream (CRATE VERSION)` note saying what to check when the library moves. `scripts/upstream-notes.py` lists them and fails, in CI and in `scripts/test-all.py`, when `Cargo.lock` no longer has the version a note names. The files with a one-line overview got the decisions and dependencies behind them (the model's path across the plugin interface, the layout's reference pictures, the folders' rule for the Flatpak, and more).
- **`oxiguitar-cli play` waits on the sound device, not on timers**: each of the device's callbacks wakes the terminal's thread, which says the bar being heard; it no longer looks every 50 ms for the first callback, guesses how long until the next bar, or sleeps 0.3 s at the end (it counts the frames handed to the device instead).
- **Libraries on their newest releases, one copy each where we can choose** (Mateus, 23 Nov 2026): object 0.41 (Mach-O sections are read at the offsets object now computes, right past 4 GB), postcard 1.2, rtrb 0.4.1, zip 9.8.1 and every other crate in Cargo.lock at its newest compatible release. Held back so the tree keeps a single copy: miniz_oxide 0.8.9 and flate2 1.1.9 (png 0.18.1 still takes miniz_oxide 0.8), quick-xml 0.41 (wayland-scanner's), nix 0.31.4 (Slint's), libloading 0.8.9 (Slint's and winit's). Two copies stay where two libraries outside our control disagree: skrifa (krilla 0.42, Slint 0.44) and tiny-skia (resvg 0.12, winit's decorations 0.11). Cargo.toml says why at each line, and what to move when.
- **`oxiguitar-audio-cpal` has its own repository** (mateusrdp/oxiguitar-audio-cpal): the layer the four audio output plugins share was never used by the core, and in its workspace it made every core build compile cpal and need ALSA's headers. Building the core on Linux no longer needs `libasound2-dev`, `libpipewire-0.3-dev` or `libclang-dev` (CI, the release jobs, the README and the Testing page say so).
- Code review: the window waits for its system window (Slint's `winit_window()`) instead of a 50 ms timer, and a file drop's other files are ignored without a 100 ms timer; the contract suite's system-call watch waits on its pipe instead of checking every 5 ms; Space and the Play/Pause button share one path; unused code is gone (an unused bar-check search, two drawing helpers, four glyphs, player actions nothing sent, a Guitar Pro default extension); the window's own Slint properties are private. rfd 0.18 (Save As starts in the score's folder on macOS too).
### Fixed

- **The interface zoom is restored at startup**: it was saved (ADR 0010) but the window opened at 100 %.

- `Cargo.lock` takes `url` 2.5.9 for RUSTSEC-2026-0592 (a stack overflow in `Url::origin()` on nested `blob:` URLs), which failed CI's advisories check. OxiGuitar itself opens no URLs; the crate comes in through Slint's compiler and webbrowser.

## [0.21.6] - 2026-11-22

### Added

- **Every test with one command** (mateusrdp/oxiguitar#273): `scripts/test-all.py` builds and runs all of this repository's tests on your own corpus (`--corpus DIR` or `OXIGUITAR_CORPUS`), with a progress bar, a summary to paste into an issue and a log to diagnose from. The manual has a Features page naming the tests of every feature (CI checks it) and a Testing page.
- `oxiguitar-plugin-test --with NEEDED.oxp` checks a plugin beside the plugins it needs (an amp model plugin beside the MIDI plugin), checking only the plugin given.
- `scripts/test-no-network.sh`: a whole session of the app and the command-line program under strace, failing at any attempt to open an internet connection (one of the full run's stages on Linux).
- `scripts/new-repo.sh` starts a repository with the test runner, the corpus helper, a `tests/suite.json`, an empty Features page, the Features page step in CI and the rule in CLAUDE.md and CONTRIBUTING.md.

### Fixed

- **Find Fingering never puts a struck note on the string of a note still ringing**: a note held over the beat keeps its string, and the open strings are tried when nothing else fits (found on the corpus by the runner).
- **Transposing keeps a note's chosen spelling only when it still spells the new pitch**: the letter moves with the interval.
- **Fit Bars keeps a tied note's dynamic** on the pieces after the first.
- `new-repo.sh` wrote CLAUDE.md with an unescaped command substitution in the sign-off rule.

### Changed

- **The manual covers only what the core delivers** (#325): each plugin has a manual of its own, published from its repository, and the packages manual lists them. The pages on amp models, better sounds, audio export and the recorded examples moved to those manuals; "The official plugins" is now "Plugin manuals", a short page that points to the packages manual. `scripts/enable-pages.sh` turns on Pages for every repository, and `new-repo.sh` does it for a new one and copies the `PACKAGES_TOKEN` secret in.

### Added

- The manual lists the **AI assistant** plugin (`oxiguitar-ai`, for #227) among the official plugins.

## [0.21.5] - 2026-11-20

### Added

- **Plugin interface 1.14** (the SDK crates are at 1.14.0; for #227, a chat with a language model as a plugin of its own): everything is generic, and the core holds nothing of the plugin. A plugin can draw controls of its own on a **surface**, a drawing at the window's scale that is told its size and takes the keyboard (named keys, Ctrl and Alt shortcuts, and text typed, entered through an input method or pasted), the pointer moving over it and the wheel; draw **pictures** in canvases and surfaces; **measure text** in the core's fonts; **copy** to the clipboard; **list every tool and run one**, the core's (the Tools menu, Transpose, Find Fingering, Fit Bars, Harmonize) or another plugin's, as told by its options (a tool's `options` schema) or as from its menu; and **move the caret or the selection** ([Tabs](https://mateusrdp.github.io/oxiguitar/plugin-guide/tabs.html#surfaces-interface-114), [Tools](https://mateusrdp.github.io/oxiguitar/plugin-guide/tools.html#running-tools-interface-114)).

### Changed

- **A plugin's one-line field is entered when the keyboard leaves it** too, not only on Enter, as the Song tab's fields are: text typed in a plugin's dialog is no longer lost when the user clicks OK straight away.
- **The manual's list of official plugins** has Temperament and Audio clips (#240). Neither is suggested by the packages: they are fun extras.

## [0.21.4] - 2026-11-20

### Added

- **Plugin interface 1.13** (the SDK crates are at 1.13.0; for #240, audio played along with the score as a plugin): a plugin that draws on the page is told when each of its places and every bar are played, and a drawing can run on from its box for some seconds of the music, across beats, bars and systems, ending where that time falls with the score's tempo changes, or at a jump in the playing order; drawings can be laid in the warning red; an effect that adds sound of its own can stay off a track's chord voice (`"chord_voice": false`), so it isn't heard twice; and a plugin can ask for the open score's file, to keep paths relative to it. The drawing request grew in place, since no released plugin drew: a plugin that draws needs interface 1.13 ([Drawing on the page](https://mateusrdp.github.io/oxiguitar/plugin-guide/drawing.html)).

### Fixed

- **CI no longer waits 15 minutes on a stalled Ubuntu mirror**: a runner's mirror sometimes stops answering in the middle of `apt-get`, and the step then sat until its limit, failed CI and stopped the Release workflow's wait (19 Nov 2026, on 0.21.2 and 0.21.3). The Linux jobs of CI, the test builds and the release workflow install packages with `scripts/apt-install.sh`: each try is cut off after 5 minutes, a stalled connection after 30 seconds, and it tries 3 times.

## [0.21.3] - 2026-11-19

### Added

- **Plugin interface 1.12** (the SDK crates are at 1.12.0; #294): a plugin that plays the notes its own way is also given the track's General MIDI program, each staff's tuning and capo (so it knows each note's fret), and the track's settings for it, as its track-dialog section keeps them. The request grew in place, since no released plugin used it: such a plugin needs interface 1.12 ([Playing the notes your own way](https://mateusrdp.github.io/oxiguitar/plugin-guide/playing.html)).

### Fixed

- **A performing plugin's changed settings are heard**: when such a plugin saves new settings, the next play asks it about every track again; before, it kept playing what it had answered with the old settings.

### Changed

- **The audio export plugin is `oxiguitar-export`** (#313): the WAV plugin (`oxiguitar-wav`, up to 0.1.2) is now the Audio export plugin, with WAV, FLAC, MP3 and Opus (0.2.0). The manual's Exporting audio and Official plugins pages, the README's install commands and the tests that use the released plugins name it. Remove an old `oxiguitar-wav` package or `wav.oxp` by hand: OxiGuitar uses the new plugin even while the old one is installed, and carries its settings over once.

## [0.21.2] - 2026-11-19

### Added

- **One File → Export Audio… for every audio format** (#313): the export dialog has a **Format** list with every format the installed plugins export to, and starts with the one picked last. Under it are the picked format's own choices (bit depth, rate, bitrate), from its plugin; **Export…** keeps them, **Cancel** forgets them. Before, File → Export had one entry per format, and a format's choices were set elsewhere.
- **Plugin interface 1.11** (the SDK crates are at 1.11.0): an exporter's `options` name one of its plugin's dialogs, which the export dialog shows while that format is picked. The dialog is closed with OK before the export starts, so the plugin has kept the choices by then ([Exporters](https://mateusrdp.github.io/oxiguitar/plugin-guide/exporters.html)).

- **Merge tracks** (#312): right-click a track's row → **Merge Into…** (also Edit → **Merge Track Into…**) writes the track's notes into another track and deletes it, as one step to undo. Pick the track to merge into, which of the track's voices to take (one into the voice you pick, or several voice by voice), and whether to discard unisons (a note the other track plays at the same pitch at the same moment). Where the rhythms differ, notes are cut and tied so both sound as before. Notes keep their strings and frets where they can, else move to a free string at their pitch; notes whose strings are all taken at that moment are left out after a question saying how many. A track merges only into one that can play all its notes: otherwise **Incompatible tracks** shows and the footer says which notes are out of range and suggests transposing first (a bass goes into a guitar once transposed). Drum tracks merge into drum tracks only.

### Fixed

- **A two-digit fret is typed whole with Play Engraved Beat on** (#314): typing 1 then 2 now gives fret 12. Before, the preview of the 1 counted as the song playing, so the 2 was refused or taken as a new fret. A note's preview no longer holds editing back: the next edit ends it and plays its own.
- **The app icon shows in desktop search again** (#310): the scalable icon's licence comment now sits inside the `<svg>` element, so the `<svg` tag starts within the file's first 256 bytes, where desktops look for it. CI checks this.
- **Deleting a track no longer shifts other tracks' settings to the wrong track**: a track showing another track's chords, and the colours of bars on one track, now follow their tracks when a track before them is deleted. Showing the deleted track's chords stops.
- **CI passes again after a new advisory**: RUSTSEC-2026-0543 (17 Nov 2026) marks `chrono` unmaintained, with no fix. Only Slint 1.19 uses it, so `deny.toml` ignores it like the other Slint-borne ones; revisit on the next Slint upgrade.

## [0.21.1] - 2026-11-17

### Changed

- **Plugin interface 1.10** (the SDK crates are at 1.10.0; ADR 0012): the core knows no shared folder's name. The two that interface 1.3 named, `soundfonts` and `nam` (`SharedFolder`, `Folders::shared`), are retired: a plugin asks for its shared folders by name (`host.folder`, interface 1.8). Older plugins still load, but find no shared folder through `folders()`: MIDI and NAM versions that ask by name are needed.

## [0.21.0] - 2026-11-17

### Changed

- **The core owns nothing of a plugin** (Mateus, 17 Nov 2026; ADR 0012; oxiguitar-midi#19): a plugin shows its settings in a dialog of its own, with **OK** and **Cancel**, opened from its menu entry (the MIDI plugin's **Plugins → MIDI Sound Sets…**, the WAV plugin's **Plugins → WAV Export Settings…**, once they are updated). The plugin settings window that OxiGuitar drew, and the plugin manager's **Settings…** button, are gone: the plugin manager only lists plugins and switches them on and off. Older releases of the MIDI and WAV plugins show no settings in this version.
- **A plugin's tab or dialog changes in place**: when a plugin answers after a click, a pick or a typed value, only the widgets that changed are set, so a list you have open stays open and keeps the keyboard (oxiguitar-midi#19), and each widget still shows exactly what the plugin says. Before, a row that changed was made anew.
- **The core names no plugin** (ADR 0012): the empty page says "open a score" (not "a Guitar Pro file"), `oxiguitar-cli`'s help and man page no longer name Guitar Pro, "nothing can play" no longer names the MIDI plugin, and a sound error shows the plugin's own words without a link of the core's to the MIDI plugin's Better sounds page (the plugin gives its own).
- **Plugin interface 1.9** (the SDK crates are at 1.9.0): a tool can say it doesn't edit the score (`"edits": false`), so its menu entry works with no score open and it runs while the song plays; and whenever a plugin that plays sound saves changed settings, by any route, OxiGuitar prepares the sound again (before, only the settings window did). The settings window's manifest key `settings_window` and the SDK's `Plugin::settings_window` are retired; its two requests keep their place, never sent, so older plugins still load. The test plugin's settings dialog is the example to follow, and the plugin guide's Settings page shows how.

## [0.20.1] - 2026-11-17

### Added

- **Drum entry** (docs/parity.md, gap 1; `docs/design/drums.md`): drum tracks can be written. On the drum staff, move the caret to a line or space and press Enter for the drum the kit puts there, or 1 to 9 for the others sharing it (snare, side stick, electric snare, hand clap; closed and open hi-hat), as in Guitar Pro 8; Backspace takes it away, and a beat holds one drum a line or space. **Drum tablature**: a drum track's TAB button shows each drum as its General MIDI number on six lines (cymbals, hi-hats, toms, snares, floor toms, bass drums), and two digits typed there enter that drum. The Note tab names the drum and changes it to any General MIDI drum. One General MIDI kit map, shared by the engraver and the editor, places every drum.
- **The mixer is saved in the file** (docs/parity.md, gap 2): each track's volume, pan, mute and solo, as you set them in its row, go into the score, so saving writes them and the next opening has them, where until now they lasted only until OxiGuitar closed. Every format writes as much as it holds (Guitar Pro 7-8 and TuxGuitar all four; Guitar Pro 5 volume and pan to sixteen steps, and mute and solo; MusicXML and MIDI files volume and pan). Mute and solo are saved as they are, as Guitar Pro and TuxGuitar do. A mixer move marks the song changed and is one step for **Edit → Undo** (a whole drag of a slider is one step); the mixer still moves while the song plays.

### Changed

- **Slint 1.19.0, the latest release** (#271): the app no longer stays on Slint 1.17.1. On Wayland, copy and paste still go through the window's own connection, which works on every compositor, GNOME and Flatpak sandboxes included. Slint 1.19 also brings its own fixes (spin boxes, Flickable, popups and menus, double-clicks at the system's interval). The Track tab's Capo and Frets rows are now as tall as the rows around them, and the plugin manager's "No plugin files were found." and the plugin settings window's message keep inside their box.
- **The rule for platform code** (Mateus, 17 Nov 2026; ADR 0011, which supersedes ADR 0009's "no X11 crate in the Wayland build"): our code (the app and our plugins) never looks at the environment to choose what to do; other people's plugins may, but shouldn't, and the plugin guide says so. Each build knows its display system when it is built, so a build with both the `wayland` and `x11` features no longer compiles, and the host no longer guesses it from `WAYLAND_DISPLAY`: the CLI and tests, which draw nothing, say they have no display (`oxiguitar_host::NO_DISPLAY`; `oxiguitar_host::display_system()` is gone). Libraries are theirs. `scripts/check-display-crates.sh` now checks that each Linux build turns on only its own windowing backend, and that our Rust code names no session variable.
- cargo-deny no longer ignores RUSTSEC-2024-0436 (`paste`) and RUSTSEC-2026-0206 (`rustybuzz`): Slint 1.19 doesn't use them.

### Documentation

- **The parity check covers Power Tab Editor** (#274): a section in `docs/parity.md` compares OxiGuitar with Power Tab Editor 2.0 and 1.7's tools. Nothing changes the ranked gaps; three small tools are noted (replacement, naming the chord under the caret, autosave with recovery) and reading `.ptb` and `.pt2` stays with #223.
- **The feature-parity check before the beta** (ROADMAP.md, "Then we stop"): `docs/parity.md` compares OxiGuitar 0.20 and its official plugins with Guitar Pro 8, TuxGuitar 2.1 and alphaTab 1.8 (notation, editing, playback, files, display), and ranks the gaps for Mateus to place before the beta, after v1.0 or never. Drum entry, the mixer saved into the file, volume, pan and instrument automations, image export, a speed trainer and instrument views lead the list.
- The manual's Flatpak section lists the wah plugin's package, `io.github.mateusrdp.OxiGuitar.Plugin.wah`, with the others.
- **Installing the Flatpak**: the manual's Linux page and the README add Flathub before our repository (`flatpak install` from our repository alone stops when Flathub, where the runtime comes from, isn't set up), and the README gains a Flatpak section.
- `docs/parity.md` and ROADMAP.md record Mateus's placing of the gaps (17 Nov 2026): the mixer saved in the file and drum entry go into v1.0; every other gap stays out of it.
- The manual's Amp models page and the player's design say where the NAM plugin's faster engine (NeuralAmpModeler-rs 2.0) now plays: ARM64 under Linux, Apple Silicon Macs, and PCs with AVX2 and FMA on Linux (oxiguitar-nam#16).

## [0.20.0] - 2026-11-16

### Added

- **The wah-wah plugin in OxiGuitar's packages:** the `.deb` and `.rpm` suggest `oxiguitar-wah`, as they suggest the amp models and the equalizer, and the README's and manual's install instructions include it (its first release, 0.1.0, needs OxiGuitar 0.20.0).
- **Plugins own their tools: plugin interface 1.8** (#293, #250). A plugin can now, with no change to OxiGuitar:
  - put **buttons on the palette**, in one of its sections or a section of its own, with a music symbol or a short text (`palette` on a tool of the manifest);
  - put **entries in any menu**: File, Edit, View, Tools, Help, the right-click menus of the page and of a track, or a menu of its own between Tools and Help (`menu`);
  - open **dialogs**, tabs whose area is `dialog`, with the same widgets and canvas as a tab and OxiGuitar's OK and Cancel (`Host::open_dialog`, `Tab::closed`), and bring one of its tabs to the front (`Host::show_tab`);
  - ask for the **selection** as it is now (`Host::selection`) and read the **engraved page**: every page's drawing and where each beat is on it (`Host::engraving`);
  - keep **its own data on the score, a bar, a staff's bar, a beat or a note**, and **marks on beats** (`BeatExt::Plugin`, `BeatExt::Mark`): they follow the beat through every edit, the marks are engraved over the beat, and both are saved in the `.oxg` file beside the score, since no score format holds them;
  - **follow the score as it plays** in an effect (`follows_score`: every beat the track plays, with its marks and the plugin's data, and the score's time with each block of sound), and say where the effect goes in a track's chain by default (`order`);
  - **draw anything on the page** where it keeps data (`draws`, a `Drawer`): boxes of lines, shapes and text in staff spaces, engraved in a lane of their own above the staff, printed and exported with the rest; asked only about its own places, and not asked again while they don't change; a click or double click on what it drew goes to it (`Drawer::clicked`);
  - **play the notes its own way** (`performs`, a `Performer`): given each track's notes as the score gives them, with its beats' marks and data, it gives them back as they should sound, changed, added or left out; performing plugins take turns, a track is asked about again only when it changed, and the cursor, practice and audio export follow what is played;
  - give its tools **keys** (`shortcut`, with Ctrl or Alt), which run them after OxiGuitar's own keys and are listed in Help's shortcuts;
  - put **buttons in the toolbar**, in a Plugins section all plugins share (`toolbar` on a tool);
  - have **shared folders of its own name** beside `plugins`, in the user's folder, the system's and the program's (`folders` in the manifest takes any name; `Host::folder`);
  - be anything a file format's own plugin makes of it: OxiGuitar no longer treats one format as the fullest (see Changed).

  The plugin guide has a section for each (Tools, Tabs, Instruments, Formats, Interface versions); the design is in `docs/design/plugins.md`, "Interface 1.8". The SDK crates are at 1.8.0. Released plugins keep working.
- **Wah-wah marks can be played** (#250), by the new Wah-wah plugin (`oxiguitar-wah`): it adds Closed and Open Wah-Wah to the palette, with an editor for each mark's curve (the pedal across the beat) and Q, and a wah pedal on any track that the marks rock, a Cry Baby by default. The pedal is off on beats without a mark.

- **Crash reports that name the plugin** (Mateus, 16 Nov 2026). Plugins run inside OxiGuitar, so one with a bad bug can crash it. OxiGuitar now writes a report when it crashes (in the `crash` folder of its user folder, and to the terminal), naming the plugin that was running or whose code crashed, with the offset in its file. The next start says which plugin it was, where the report is, and links to the plugin's page.

### Changed

- **Help → About links to the credits** (CREDITS.md, in the browser) instead of naming some of them itself; CREDITS.md names the projects without their versions (Mateus, 16 Nov 2026).
- **The footer shows what a tool did**: the sentence a tool gives about its run ("Moved 312 notes up an octave."), and what a plugin says after a click on its drawing (Mateus, 16 Nov 2026). Other information still isn't kept: the footer holds warnings and errors.
- **Saving a score in a format that can't hold all of it** (Mateus, 16 Nov 2026). Save always writes the file's own format; OxiGuitar no longer saves a .gp file beside it instead, and names no format as the fullest. When the format can't hold something, the question lists what and offers **Keep Them in the .oxg File**, **Save Without Them** or Cancel. Kept, the whole score goes into the file beside the score (`song.gp5.oxg`): OxiGuitar opens it from there, with nothing lost, for as long as the score file is the one it saved; other programs see what the format holds. If another program changes the score file, OxiGuitar shows the file as it is and says so. The choice holds for later saves of that file. A file whose format no installed plugin writes (Guitar Pro 3 and 4, .gpx) asks for Save As. `oxiguitar-cli` reads a kept score the same way.

- **Plugins' tools moved from the Tools menu to a Plugins menu**, between Tools and Help, unless a plugin names another menu. The palette has a Plugins section for buttons whose plugin names none, and a plugin's tab that names no area goes to the right panel.
- **Closed and Open Wah-Wah left OxiGuitar's own palette**: the Wah-wah plugin adds them. Wah marks of a file are still read, drawn and written without it.
- A track's effects without an order of the user's run by each effect's `order` in its manifest (pedals, then amp models, then equalizers) instead of a list of plugin ids in OxiGuitar.
- The window tells plugins where the caret is when a score opens, not only when it first moves.
- **Finding the plugins at start no longer reads each plugin file's symbol table**: a Linux or macOS plugin's manifest is found from the file's headers alone. A folder of plugins that aren't stripped (a contributor's debug builds, megabytes of symbols each) is read about five times faster; released plugins, which are stripped, read as before.
- The advice shown when no plugin opens files, plays or sends sound out names no particular plugin; it points at the page of official plugins.

## [0.19.2] - 2026-11-15

### Added

- **Harmonize…** (#235): chords found for the music and written above the caret's track with their diagrams, as one step for Undo (Tools → Harmonize…, or right-click on the page). The caret's track is the melody; by default the other tracks but drums are heard too, as the accompaniment, whose notes and lowest note say most. A dialog chooses plain chords or sevenths and suspended chords too, one chord a bar or changes inside bars, whether the chords already there are replaced or kept (the new ones are then fitted around them), and whether it listens to every track or to this track only; a tickbox harmonizes the whole song rather than the selected bars (ticked from Tools, unticked from the right-click menu). The chords are found in the key of the bars' key signature, and the footer warns when the notes fit another key better. Our own search for the cheapest chain of chords, with numbers counted in the POP909 dataset (`docs/design/harmonize.md`, `scripts/harmony/measure.py`).
- **Copy Bars, Cut Bars and Paste Bars** (#287): Ctrl + Shift + C, Ctrl + Shift + X and Ctrl + Shift + V, also in the Edit menu. They work on every bar the selection touches, whole, from the caret's track or from all tracks, as a small dialog asks. Cut Bars then takes those bars out of the song. Paste Bars puts them in as new bars before or after the selected bars: with all tracks each track gets back the bars copied from it and the others get bars of rests; with only this track it takes its own copied bars.
- **Play Engraved Beat toggle** (#246): Edit → "Play Engraved Beat" (ticked by default) plays a 1-beat preview of the edited track when a note is inserted or deleted — only the caret's track sounds (temporarily soloed), same instrument and effects as normal playback. Ticking it off disables the preview. Persisted in `settings.json` under the `view` key.

### Changed

- **The chord dialog is redesigned** (#278, with #263 and #264): a name, a voicing and a diagram that follow one another, and nothing else on a small card. **Name** takes a chord written in any convention (Em7b5, Em7-5, Eø, C△7, CM7, F-, G°7, D+) and lists every name the diagram's notes can take, one for each note as the root; **Voicing** takes the frets in inline notation, low string first (`x 0 2 2 1 0`, or `x02210`), and lists the ways to play the name on the track's strings, easiest first; a click on the diagram rewrites the voicing and the name at once. Typing a name sets the easiest way to play it unless the diagram already plays it; changing the notes keeps the name if it still fits and takes the first that does otherwise. A name OxiGuitar can't read is kept as typed. Guitar Pro 8's chord builder, the list of the track's chords and "Remove the chord" are gone: the track's chords are in Name's list while the diagram is empty, and OK with Name and Voicing empty takes the chord off the beat. Names are read and notes are named by the [chordparser](https://github.com/PauSala/chordparser) crate (Pau Sala, MIT).
- **Chord notation styles** (#264): the dialog's **Style** shows chord names as Popular (Em7b5, Cmaj7, Gdim7, Daug), Jazz (Eø7, C△7, G°7, D+), Compact (Eø, CM7) or Custom (as typed), and **Apply** rewrites every chord of the song in the style, as one step for Undo. The styles are read from `chord-styles` in settings.json, where they can be changed and added to (the manual's Editing page, "Chord styles"); a settings.json without them is given these four. A chord the style has no entry for stays as written.
- **The chord dialog remembers** the style and whether "Add diagram" was ticked (#263), in settings.json under `chord`, and uses them for the next chord.
- Harmonize, keeping the chords already there, now reads chords named in other conventions (C△7, F-, Bø).
- **Paste no longer squeezes several bars into one** (#267): pasted beats take the place of what the caret's voice holds from the caret on and run on over bar lines, each bar filled to its time signature (a note a bar line cuts goes on tied), with bars added at the end when needed. Eight bars copied and pasted at the start of a bar land bar for bar. Bars copied across tracks and pasted with Ctrl + V give bars of rests, not empty bars, to the tracks that weren't copied.

### Fixed

- **CI's Speed budget job passes the workflow's token** when it downloads the released Guitar Pro plugins, like the test job: anonymously, the GitHub API's limit shared by the runners answered 403 and failed the job.
- **Play button now starts playback when a new song is loaded** (#284): the `play-pause` action handler now returns the `Vec<Do>` result from `play()` so `act()` can execute the commands (e.g. opening the audio output), instead of discarding it.
- **Cross-referenced chords now persist in `.oxg` files** (#268): the `chords_from` setting is now saved and loaded from the sidecar file, so "Show chords from" survives closing and reopening a score.
- **File → Export audio now shows the dialog again** (#281): the export dialog and its progress window were removed from the window in 0.11.0 (#188), so choosing the menu item did nothing visible. Added them back.

### Removed

- **Special Paste** (#287): its keys, Ctrl + Shift + V, now paste bars, and Paste always replaces what is there, so pasting several times or inserting beats is no longer offered.
- **Clef, Time Signature and Key Signature tools from the left palette** (#277): these tools did nothing — their functionality already lives in the Bar tab of the right inspector sidebar. Removed from the palette, shortcut map, dialog mapping, drawing functions, and tests.

## [0.19.1] - 2026-11-11

### Added

- **Drag-to-select beats on the score canvas** (#262): click and drag to select a range of beats — the selection updates in real-time. Same (track, staff, voice) produces beat-level selection; crossing boundaries produces bar-level selection.

## [0.19.0] - 2026-11-11

### Fixed

- **Bar colour picker now works on all bars** (#272): the colour swatches in the Bar tab sidebar apply to every bar, and muting still greys out voices correctly — `mute_from` now converts both `Paint::Ink` and `Paint::Custom` to `Paint::Muted`.

### Added

- **A Flatpak** (#163): each release carries `OxiGuitar-VERSION-x86_64.flatpak` and `-aarch64`, the app built in the Freedesktop SDK on the org.freedesktop.Platform 26.08 runtime, with both builds and the `oxiguitar-start` launcher choosing between them as the AppImage does, in Flatpak's default sandbox. It holds no plugin: each plugin is a Flatpak extension of its own, and oxiguitar-packages serves the app and the plugins from a Flatpak repository. The manual's Linux page says how to add it, and where the Flatpak's own plugin, sound set and amp model folders are.

### Changed

- **The README's Status** says where OxiGuitar stands at v0.18.0 (it still described v0.13.0).
- **The plugin template** (`docs/plugins/template`) builds against the v0.18.0 SDK (interface 1.7) instead of v0.11.0. Its manifest still asks for interface 1.1, as the guide explains.
- **The Linux packages** (`.deb` and `.rpm`, and `debian/control`) suggest `oxiguitar-musicxml` and `oxiguitar-midi-file` as well as `oxiguitar-nam` and `oxiguitar-eq` (#223).
- **The roadmap drops MuseScore and ABC files** (Mateus, 9 Nov 2026): the format plugins still to come are TuxGuitar's. The manual tells MuseScore and ABC users to export MusicXML.
- **TuxGuitar files** (#223, #171): the roadmap, README and manual (official-plugins.md, opening.md, saving.md, install-linux.md) list the TuxGuitar plugin, `oxiguitar-tuxguitar`, which opens and saves TuxGuitar 2's `.tg`, and the Linux packages (`.deb`, `.rpm` and `debian/control`) suggest it.

## [0.18.0] - 2026-11-09

### Added

- **Plugin interface 1.7**: format plugins can recognise XML files by their first element (`xml_root`), wherever the declaration, comments and document type leave it, and ZIP containers by their root file's first element (`container_root`), as compressed MusicXML (`.mxl`) and MuseScore's `.mscz` need (#223). The SDK crates are at 1.7.0.

### Changed

- The plugin contract suite's "its signature alone" is now the smallest file the signature recognises: its hexadecimal bytes, its ZIP member and its first element included.

## [0.17.0] - 2026-11-08

### Added

- **The rest of the palette works** (v0.17, `docs/design/palette.md`): every notation tool that said "comes in M5" now edits the score, on the caret's note or beat or on every one selected, each one step for Undo. Slurs (Legato), crescendo and decrescendo hairpins, 8va, 8vb, 15ma and 15mb lines, and extended barres cover the selected beats. Fermatas (short, medium or long from the Note tab), upper and lower mordents, turns and inverted turns, wide left-hand vibrato, slight whammy-bar vibrato, fade-out and volume swell, sustain pedal (down, up, off), open and closed wah, arpeggios up and down, rasgueado (its pattern from the Note tab), finger and thumb golpe, pick scrapes, dead slap, string numbers, slash notation, beaming (automatic, forced, broken, secondary broken) and Force Groups. Double flat to double sharp spell the note with that accidental, and Change Accidental steps through its spellings. Left- and Right-Hand Fingering step through the fingers. Single and Double Repeat Sign repeat the bar (or two bars) before, copying them; editing such a bar takes the sign off. Nested N-tuplet puts a tuplet inside another.
- **The marks are drawn** (`docs/design/engraving.md`, "The rest of the palette"): fermatas, ottava lines (the notes under them where they are written) and extended barres over the staff; slurs, carried across lines; hairpins and the sustain pedal under it; ornaments, left- and right-hand fingers and circled string numbers on the staff; fades, rasgueado, wah, golpe, pick scrapes and dead slaps in the techniques' lane, with room made for them; whammy-bar curves in place of a bare "w/bar"; arpeggios; slash noteheads; forced and broken beams; forced tuplet groups and nested tuplet brackets; repeat signs in place of the bars' music.
- **Courtesy signatures**: a key or time signature that changes at the start of the next line is shown at the end of the line before it.
- **The marks are heard** (the manual's Playback page, "How the marks sound"): fermatas hold every track; hairpins move towards the next dynamic; mordents and turns play their neighbours in the key; fade out and volume swell shape the note; the pedal lets notes ring; arpeggios roll; rasgueados strike once a finger; golpes and dead slaps are muted knocks.
- **Multivoice** (Ctrl + M, the palette's button): every voice in ink, the caret stepping through every voice's beats and onto the voice whose note is on its string; Ctrl + 1 to 4 leave it.
- **Design Mode** (View → Design Mode, the palette's button): each line of the Page and Parchment layouts shows how many bars it holds; right-click on a bar for one bar more or less on its line, or the automatic layout from there. A track shown alone has its own layout, several tracks the score's; each change is one step for Undo. Lines that can't hold the bars set for them hold as many as fit, their count in red.
- **A note's spelling is kept**: a file's own spelling of a note (A flat rather than G sharp) is kept where it isn't the one OxiGuitar would choose itself.

### Changed

- **Plugin interface 1.6** (the SDK crates are at 1.6.0): the score version 2 carries every new mark as an extension, version 1's fields keeping what they held (a plugin made for 1.5 still sees a fade-in and a vibrato). A file written by a plugin made for an older interface now names, among its losses, each kind of mark that plugin couldn't receive.

## [0.16.0] - 2026-11-08

### Added

- **Fit Bars to Time Signature…** (#222): after changing a song's time signature, fits the bars that no longer add up, in every track, as one step for Undo (Tools for the whole song, or right-click on the page for the selected bars). **Re-bar** lets the music flow across the bar lines: notes keep their lengths, those crossing a new bar line are tied across it, bars are added or removed, and the song sounds the same; repeats, endings, sections, directions, double bar lines and changes of time or key keep their bar lines, and a passage that doesn't fill its last bar leaves it short (marked red). **Stretch** keeps each bar's notes, scaled to fill its time signature, with tuplets where no plain value fits (3/4 to 4/4: a half-note triplet; 4/4 triplets in 3/4: sixteenths). Tempo changes keep their moment, lyrics stay on their notes and a pickup stays a pickup. The manual's Editing page has a section on it.

## [0.15.0] - 2026-11-08

### Added

- **Find Fingering** (#157): a string and fret for every note of the selection (right-click on the page, or Edit → Find Fingering for Selection), a track (right-click on its name) or every track (Tools), as one step for Undo. It searches the whole passage for the way through it that asks least of the left hand: shapes four fingers can hold (the index barring, the thumb on a bass string in chords), small shifts along the neck (dearer the faster the music), few skipped strings, the bass note kept ringing, the beat's chord diagram followed, hammer-ons, pull-offs, slides and ties on one string. No part of the neck is preferred for its own sake. Every note keeps its pitch, and harmonics stay the same harmonics. Beats no hand plays comfortably get a text: "Hard: stretch", "Hard: fingers" or "Hard: shift". A tie that continues nothing becomes a plain note. On the Guitar Pro corpus it keeps every note's sound and takes at most 0.06 s a file. The manual's Editing page has a section on it.
- **Notes a file gives only as pitches get a string and fret as it opens**, on every staff with strings, by the same search: the format plugins for MusicXML, MuseScore, MIDI files and ABC (#223) only have to give pitches. `oxiguitar-cli` does the same.
- **Knowledge graph analysis** (Understand Anything): the `.ua/knowledge-graph.json` captures the project's architecture — 662 nodes across 7 layers and a 10-step guided tour — for navigation and documentation. Generated by the `/understand` command.

## [0.14.0] - 2026-11-08

### Added

- **A track's sections in the Track tab work while the song plays** (#232, from oxiguitar-eq#7): the equalizer's bands and mode and the amp's Input and Output change the sound as you move them, gliding there so nothing clicks, with the equalizer 0.2 and the amp plugin 0.3. The change is saved beside the score as before and is one step for Undo. What has to load something (another Sound set, the amp turned on or off, another model or cabinet) is kept and heard the next time Play starts, without stopping the song. Moving a section, Undo and every other edit still wait for Pause or Stop.
- **Plugin interface 1.5** (frozen with this release; the SDK crates are at 1.5.0): an effect can follow its track's settings while it runs. `Effect::update(prepare, previous)` reads the new settings off the audio thread into an `Update`, and `Processor::apply(update)` takes it on the audio thread between two `process` calls; both default to doing nothing, and an effect that doesn't follow is prepared again when the song next starts. New messages `Request::UpdateEffect` and `Answer::Updated`; the SDK's glue hands updates over without a lock. The contract suite checks that taking an update allocates nothing and makes no system call. The plugin guide's Instruments page says how ("Following settings while the song plays"). A plugin built with this SDK needs OxiGuitar 0.14 or later.

### Changed

- The test plugin's effect `gain` scales a track by its section's level (half by default) and follows a new level while it runs.

## [0.13.2] - 2026-11-07

### Fixed

- **The MIDI plugin's settings drop-down lists reach the window's edge and follow it when it is resized**, so long option strings are never cut off.

## [0.13.1] - 2026-11-04

### Changed

- **A plugin's settings window opens twice as large (960 by 640), and its drop-down lists stretch to the window's edge** and follow it when it is resized, in the settings window and in the panels that show a plugin's tab. The names of sounds are long and were cut short by drop-downs as wide as their longest option; the list that opens is as wide as the box.
- The manual's page on better sounds says how to put a set in by hand: keep every file and the folders, just unpack it into the `soundfonts` folder, WAV or FLAC, how to keep only the patches you like, and how to name what the lists show (`oxiguitar-set.json`).

### Removed

- **The Homebrew tap is dropped** (Mateus, 4 Nov 2026: Homebrew no longer supports Intel Macs, most of OxiGuitar's macOS users): publishing a release no longer tells `mateusrdp/homebrew-oxiguitar`, and the README and the manual no longer offer `brew`. macOS has the `.dmg` and each plugin's `.pkg` installer, which need no password and do not need Homebrew. Anyone who installed with `brew` can keep the casks they have; they will not be updated.

### Changed

- The manual says the sound-set installer's sets play by themselves (the MIDI plugin uses a set for the row its `oxiguitar-set.json` names), and that the Linux packages install them as they are installed, and the Acoustic guitars row is two: Nylon-string guitars and Steel-string guitars.
- The manual describes the short names the MIDI plugin lists sets by (`FreePats: Electric Guitar FSBS (clean)`) and the installer's choice of every patch or only the recommended one.

## [0.13.0] - 2026-11-04

### Changed

- Publishing a release tells the package repositories and the Homebrew tap by itself (`publish.yml`, #226, as each plugin's does), so the apt and dnf repositories and the tap follow without running their workflows by hand.
- The plugins' release workflows (`plugin-release.yml`, `plugin-publish.yml`) and their packaging scripts moved to [oxiguitar-packages](https://github.com/mateusrdp/oxiguitar-packages), where plugin repositories call them `@main`: a change to the packaging no longer waits for an OxiGuitar release. The plugin guide's Building page says so.
- The manual is up to date with plugins released on their own (they no longer come in OxiGuitar's download; an old bundled plugin left in your plugin folder outranks the new ones, so delete it), opens the Better sounds page with the sound-set installer (half of #146), and names the Track tab among the right panel's tabs.
- The right panel widens as far as the window allows (it stopped at 500 px), and its Song, Track, Bar and Note tabs scroll sideways when their contents can't be narrower than the panel, instead of pushing them off to the right.

### Added

- **Play a track's chords** (#151): the Track tab's "Play its chords" plays the track's chord diagrams, each until the next one, as a downstroke of the strings it shows, with the track's instrument and effects but as a part of its own, so a distorted guitar's chords go through their own amp instead of piling into the track's. Saved beside the score.
- The order of a track's effects is the user's (#152): in the Track tab, the section of each plugin with an effect for the track (the NAM amp, the equalizer) has up and down arrows, and the track's effects run in the order the sections stand. The order is saved per track in the song's `.oxg` file (`"effects"`, by plugin id; one step to undo); without one, the amp runs first, then the equalizer, then any other effect as found. Effect sections come after the others (such as the MIDI plugin's Sound).
- The `.deb` and `.rpm` of `oxiguitar` and `oxiguitar-x11` (and `debian/`) suggest `oxiguitar-eq`, the new equalizer plugin, beside `oxiguitar-nam` (#152).
- The manual covers clean and distorted guitars (#152): the MIDI plugin's three electric rows and a track's own Sound (Better sounds), feeding an amp model a clean guitar and the equalizer after it (Amp models), each track's sound and the order of its effects (Playing a score), and the Equalizer plugin (The official plugins).
- The reusable plugin release workflow takes `suggests-deb` and `suggests-rpm`, so a plugin's `.deb` and `.rpm` can suggest other packages (the MIDI plugin suggests `oxiguitar-bettersounds-soundfonts`).

### Fixed

- On a file with several guitars, picking an instrument for one in the Track tab no longer makes every other guitar show that instrument (#204). Only the shown value was wrong (the sound followed each track's own instrument): a drop-down, tickbox, number or text field the user had changed kept its own value when the tab showed another track or bar with the same rows. The Song tab's fields likewise.
- Text that another voice holds (as Guitar Pro can save it on voice 2) can be changed and removed: Shift + T, Edit → Text… and the Beat tab's Text show and edit the text drawn at the caret's beat, whichever voice holds it (#153). New reference `beat-text-in-voice-2`.
- A sound set picked in the MIDI plugin's settings window (or any change to the settings of a plugin that plays) takes effect at once: playback stops, the instruments are prepared again with the new sets, and the next Play uses them; no restart (#143).

## [0.12.1] - 2026-11-03

### Changed

- The `.deb` and `.rpm` packages of `oxiguitar` and `oxiguitar-x11` also recommend `oxiguitar-alsa` and `oxiguitar-pipewire`, the audio output plugins: without one OxiGuitar has no way to play sound.

## [0.12.0] - 2026-11-02

**The plugins now live in repositories of their own** (#165), each with releases, packages and updates of its own: [oxiguitar-guitarpro](https://github.com/mateusrdp/oxiguitar-guitarpro), [oxiguitar-midi](https://github.com/mateusrdp/oxiguitar-midi), [oxiguitar-nam](https://github.com/mateusrdp/oxiguitar-nam), [oxiguitar-wav](https://github.com/mateusrdp/oxiguitar-wav) and the audio outputs [oxiguitar-alsa](https://github.com/mateusrdp/oxiguitar-alsa), [oxiguitar-pipewire](https://github.com/mateusrdp/oxiguitar-pipewire), [oxiguitar-wasapi](https://github.com/mateusrdp/oxiguitar-wasapi) and [oxiguitar-coreaudio](https://github.com/mateusrdp/oxiguitar-coreaudio). Plugin interface 1.4, frozen in 0.11.0, is unchanged: the plugins of 0.1.0 work with this release as they are.

### Changed

- `plugin-release.yml` and the packaging scripts take several plugin files for one package, as the Guitar Pro plugins need (#165): the build script writes a `FILE-VERSION-SYSTEM-ARCH.oxp` for each, and the zip, the `.deb`, the `.rpm`, the Windows installer and the macOS `.pkg` hold all of them. A new `package` input names the crate whose version is the release's. The trial run builds two test plugins to try it.
- The core's tests read Guitar Pro files, play and export through the latest releases of the plugins (`scripts/released-plugins.sh`; `OXIGUITAR_PLUGINS_DIR` points them at a local build instead). The tests may download our own releases; the program never downloads anything.
- The `.deb` and `.rpm` recommend `oxiguitar-guitarpro` and `oxiguitar-midi` and suggest `oxiguitar-nam`, instead of depending on `oxiguitar-plugins-basic`.

### Removed

- **The plugins are no longer part of OxiGuitar's downloads.** The Windows zip, the macOS app, the AppImage and the `.deb` and `.rpm` hold the program alone, and `oxiguitar-plugins-basic` is gone. Without a Guitar Pro plugin and a MIDI plugin, OxiGuitar can open and play nothing (the startup check says so). Install them from the [apt and dnf repositories](https://github.com/mateusrdp/oxiguitar-packages) (`apt install oxiguitar` brings `oxiguitar-guitarpro` and `oxiguitar-midi`, and suggests `oxiguitar-nam`), from the Homebrew tap, or from the plugins' releases (a zip with the plugin file alone, or an installer), as the manual's install page says.
- The `oxiguitar-formats` crate and the plugins' source (`plugins/`) moved with them; only the test plugins stay, for the contract suite and the app's tests.

## [0.11.0] - 2026-11-01

A pre-release, with every plugin still inside, that releases what milestone M4 built (MIDI with SFZ, NAM, WAV export, the audio outputs) and **freezes plugin interface 1.4**: the plugins move to repositories of their own from here (#165), and depend on this tag. The SDK crates are at version 1.4.0; from now on they change only by interface 1.5. The MIDI plugin has a new id, `oxiguitar.midi`, and takes over the settings of `oxiguitar.soundfont`.

### Changed

- **The Inspector is now the Bar and Note tabs** (#177), beside the Song tab on the right. **Bar** shows the caret's bar and each voice's beats as before, and now holds everything the Bar dialog did: time signature, free time, key, clef, tempo, feel, repeats and how often they play, alternate endings, section, double bar line and directions. **Note** shows the caret's note and beat as the Inspector did. The Bar tab's fields change the bar as you use them, each change a step to undo, and change all the selected bars when several are selected. The Bar dialog is gone, with its entries in the Edit menu and the page's right-click menu: click the **Bar** tab instead. Ctrl + K, Ctrl + /, D, Shift + Insert, the palette's bar tools and a double-click on a time signature show it. Keys are shown shorter in the key drop-down ("G / Em (1♯)").
- **Track Properties is now the Track tab** (#177), the first tab after Song on the right. It holds what the track dialog did (name, short name, instrument, strings, capo, frets, tuning) and the plugins' sections, such as the amp model, and changes the track as you use it, each change a step to undo, so you can adjust an amp while the song plays. A wrong tuning says why in red and changes nothing. The track dialog is gone, with "Track Properties…" in the Edit menu, the page's right-click menu and a track's right-click menu: click the **Track** tab instead; a double-click on a track's name shows it. Plugin guide: a track section's settings now go into the track after each use of a widget, not on OK.
- The AppImages are built on Ubuntu 22.04, the oldest Ubuntu LTS still in standard support, so they run on any distribution with glibc 2.35 or newer (Debian 12, Ubuntu 22.04, Fedora 36 and later) instead of 2.39. A release check fails any of their programs or plugins that would need a newer glibc. The .deb and .rpm are built on Ubuntu 24.04 as before. The plugin template builds its Linux files on 22.04 too, so they load with either.
- **Every download comes with the basic plugins**, so the one file you download opens and plays Guitar Pro files: the Windows zip holds them in a `plugins` folder beside `oxiguitar.exe`, the macOS app inside itself, the AppImage inside itself, and the .deb and .rpm depend on `oxiguitar-plugins-basic` (install the two together). The separate plugin zips are gone; a release has 18 files instead of 25. If you unzipped plugins into your own plugin folder for an earlier release, you can delete them: the newer copies that come with OxiGuitar are used.
- **The interface follows your desktop's light or dark setting** until you pick one in View → Dark Interface, and is light when the desktop says nothing. It was dark by default. A choice you made before is kept.
- **One AppImage for every Linux desktop**: it holds both the Wayland and the X11 build and starts the one for your session. It plays through ALSA, which PipeWire desktops pass on to PipeWire (the PipeWire plugin can't be built on Ubuntu 22.04); the .deb and .rpm keep the PipeWire plugin. The separate X11 AppImage is gone; the X11 .deb and .rpm stay. It brings xkbcommon's libraries along, so the X11 build also starts on systems without a desktop's keyboard libraries.

### Added

- **Release workflows for plugins in their own repositories** (#165): `plugin-release.yml` builds a plugin for Linux (x86_64, ARM64), Windows (x86_64, ARM64) and macOS and makes a zip, a `.deb` and `.rpm`, a per-user Windows installer (no administrator) and a macOS `.pkg` (no password) for it, with `SHA256SUMS`, a draft release on a `v*` tag; `plugin-publish.yml` then tells the package repositories, the Homebrew tap and winget. The packaging scripts are in `scripts/plugin-package/`, tried on the test plugin by every pull request that changes them. The plugin guide's Building page describes them.
- **The SoundFont plugin is now the MIDI plugin** (#165, plugin interface 1.4): id `oxiguitar.midi`, file `midi.oxp`, shown as **MIDI (SoundFont, SFZ)**. It replaces `oxiguitar.soundfont`: its settings and data folder are carried over once, and a score's track settings (which set a track plays) keep working. A `soundfont.oxp` left in your plugin folder is not used any more and can be deleted. The footer's one-time warning about basic sets is now a dialog (`no-sound-sets`, with **Don't show this again**). The plugin also looks in `/usr/share/oxiguitar/soundfonts`, where the sound-set installer will put recorded sets, and reads an `oxiguitar-set.json` beside a set (name, role, licence, credit) to list it by name. The NAM plugin now needs the MIDI plugin, and tells you, once each, when its folder has no amp model or no cabinet response (`no-model`, `no-cabinet`), with a link to Amp models.
- **Audio export** (PLAY-7, plugin interface 1.4): exporter plugins add entries to File → Export. One asks what to export: the whole song or the selected bars, as written or at the practice speed, with or without the metronome. OxiGuitar then plays the score through its instruments, amps and mixer as they are, faster than real time, while a progress card shows how far it has got (Cancel stops it). A cancelled or failed export leaves no file behind. `oxiguitar-cli export FILE NEW-FILE` does the same from the command line. The plugin guide has a new page, Exporters.
- **File → Export WAV Audio…**: the WAV plugin, new among the basic plugins, writes the sound as a WAV file, 24-bit at 48 kHz unless its settings (Tools → Plugins…, WAV export, Settings…) say 16-bit or 32-bit float, or 44.1 kHz; 16-bit files get dither. The manual's new page, Exporting audio, says what goes in. The .deb and .rpm hold 10 plugins (11 on x86_64), the other downloads 9 (10 in the x86_64 AppImage).
- **Amp models (NAM)**: guitar and bass tracks can play through an amp model, a Neural Amp Modeler capture (`.nam`), and a cabinet impulse response, picked per track in the track dialog's new **Amp (NAM)** section, with input and output levels. Models and impulse responses are files you put in the new `nam` folder beside `soundfonts`; four cabinets come built in (BestPlugins, through Guitarix, GPL-2.0-or-later). At a device rate other than the model's, the track is converted to 48 kHz and back, and the other tracks and the cursor wait for it. The manual's new Amp models page says where to get models and a DI guitar sound for them. The NAM plugin comes in every download. On Linux x86_64 it comes twice: `nam-x86-64-v3.oxp`, built with NeuralAmpModeler-rs (Apache-2.0) for processors with AVX2 and FMA (Intel since 2013, AMD since 2015), plays an amp track several times more cheaply and sounds the same, and is used wherever the processor has them; `nam.oxp` everywhere else.
- Of two files holding one plugin at the same version, the one built for more of this processor's features is used again, as plugin interface 1.3 promises (the plugin guide's `cpu` condition), whatever their names and folders; #166 had taken that step out. What #166 fixed stays fixed.
- Of two files holding one plugin at the same version and for the same processor, the one in your plugin folder is now used over the one installed with OxiGuitar, as #166 meant; the installed one used to win.
- The player plays each track's effects after its instrument, and lines up tracks whose effects make them late.

- The SoundFont plugin's settings window says, with a link to the manual's Better sounds page, which free recorded sets to get, and says so plainly while only your system's basic set plays. The page itself is rewritten as steps: the three recommended SFZ sets (Black and Green Guitars, Black and Blue Basses, the MuldjordKit) first, where to download each, where to unpack it and what to pick. OxiGuitar still downloads nothing: the link opens the page in your browser.
- Plugin interface **1.4** (frozen with this release): a link among a tab's widgets (`Widget::Link`), which OxiGuitar opens in the browser, `https://` addresses only. Plugins built for 1.3 load as they are.
- Plugin interface 1.4: **a plugin can need another plugin** (`needs` in its manifest, with a lowest version). When the other one is missing, too old, disabled or can't be used, OxiGuitar doesn't use the plugin, the footer shows an error saying which plugin it needs, and Tools → Plugins says why. **A plugin can take over another plugin's id** (`replaces`): the old plugin's files are then treated as older versions of the new one, and what OxiGuitar kept under the old id (its settings, its data folder, the tracks' sections saved beside scores) is copied to the new one on the first start, keeping the old copy for older versions. The plugin guide's manifest page explains both (#165).

- Plugin interface 1.4: **a plugin can show advice** (`Host::advise`): a dialog with a title, a text and up to three links, shown once the window is up and one at a time, with a "Don't show this again" box. What the user ticks is kept in settings.json under `advice`, one entry for each plugin and advice (`"advice": {"yourname.example": {"no-model": "hidden"}}`); delete a line to get its dialog back. Links open in the browser only when clicked, `https://` addresses only. The plugin guide has a new page, Advice (#165).

- **OxiGuitar says once what it can't do**: when no plugin reads files, no plugin plays a score, or (with one that does) no plugin sends the sound to your speakers, a dialog appears when the window is up, with links to the manual's new page of **official plugins** and to its install page for your system, and a "Don't show this again" box for each of the three (`advice.oxiguitar` in settings.json). Safe mode shows none. The manual has new install pages for Linux, Windows and macOS, which say where plugins go and how they will be kept up to date once the plugins have their own releases (#165).

- AppStream metainfo in the .deb, the .rpm and the AppImage, so software centres (GNOME Software, KDE Discover) and the AppImage catalog show OxiGuitar with its description, screenshots and releases.
- The release workflow runs the AppImage catalog's own test (appimage.github.io) on the AppImage: on Ubuntu 22.04, under X11, without network, with its lint, its C library check and its screenshot checks.

## [0.10.0] - 2026-10-26

A second release for testers of milestone M4: recorded guitars, basses and drums. The SoundFont plugin plays SFZ instruments, and the manual names the free sets we recommend. Still to come before v1.0: amp modelling (NAM) and WAV export. Plugin interface 1.3 is unchanged: plugins built for 0.9 load as they are.

### Added

- The SoundFont plugin plays SFZ instruments (M4 slice 5), the format of the best free recorded guitars, basses and drum kits, through a sampler of our own: every note on its exact frame, velocity layers, round robins, key switches, choke groups (a closed hi-hat stops the open one), release samples, loops, envelopes, filters and LFOs, the samples (WAV, FLAC, Ogg Vorbis) whole in memory at their own bit depth and read with a high-quality interpolator. Bends, slides and vibrato move an SFZ note's pitch as far as they need. The SoundFont plugin's settings window lists SFZ instruments; one plays only where you pick it.
- SFZ tracks play the score's effects: hammer-ons, pull-offs and legato slides play a set's recorded hammer-ons where it has them (Black and Green Guitars) and otherwise carry on the ringing string; palm mutes, dead and ghost notes use a set's recorded articulations where OxiGuitar knows them (Karoryfer's Black and Green Guitars and Black and Blue Basses), and drum kits laid out their own way play General MIDI's drums at their keys (SM Drums, Naked Drums, the open hi-hat of Karoryfer's kits).
- The manual's Better sounds page names the recorded sets we recommend, all free: Karoryfer's Black and Green Guitars and Black and Blue Basses (CC0) and the MuldjordKit drums by Lars Muldjord and the DrumGizmo team (CC BY 4.0), with where to download them safely. The Hear it page and README have them playing a band, the bass, the drums and guitar techniques.

### Changed

- The SoundFont plugin's settings window picks a set for **Electric guitars** and **Acoustic guitars** apart (an SFZ guitar is one or the other); a pick made for Guitars in 0.9 holds for both. Banjos and the other fretted instruments now go with Everything else.
- The plugin developer guide and its template plugin build against the SDK of v0.9.0 (interface 1.3), which needs Rust 1.99.

## [0.9.0] - 2026-10-26

A release for testers of milestone M4, the player: OxiGuitar plays scores in the window, out of the box on Windows, macOS and Linux with the system's own sound set or better ones you add, with the cursor on the beat being heard, the practice tools and each track's mixer. Still to come before v1.0: amp modelling (NAM), SFZ sound sets and WAV export. Plugin interface 1.3 is frozen with this release.

### Added

- The player's timeline (M4 slice 1, `oxiguitar-play`): a score as it plays, with repeats, alternate endings, D.C., D.S., codas and Fine in Guitar Pro's order, tempo changes (gradual ones exactly), swing and triplet feel, every note's start and end in seconds with its velocity and every effect (bends, the whammy bar, slides, hammer-ons, ties, let ring, grace notes, strums, tremolo picking, trills, harmonics, dead, ghost and palm-muted notes, vibrato, fades), the metronome and a bar of count-in. `oxiguitar-cli events FILE` prints it. Nothing plays it yet: the sound comes in the next slices.
- Plugin interface 1.3, its first part (M4 slice 2): a plugin can have a **settings window**, opened from Tools → Plugins with its Settings… button; add its own **section to a track's Properties…** (for the tracks it cares about), whose settings OxiGuitar saves beside the score in `FILE.oxg` (`song.gp3.oxg`), since no score format holds them, and undoes with the rest of the dialog; end a **footer message with a link** that opens in your browser (https only); and get **folders**: its own data and cache folders, and the `soundfonts` and `nam` folders beside `plugins`, which OxiGuitar creates when a plugin asks for them. `oxiguitar-cli convert` carries the `.oxg` file to the new file. The SDK re-exports serde_json.
- The player's engine (M4 slice 2, `oxiguitar-play`): it plays the timeline on its frames, at 25 to 200 % speed without changing pitch, with loops, seeking, the count-in and the metronome, mixes the tracks (volume, pan, mute, solo) and keeps the clock the cursor will follow. Plugin interface 1.3 gains instruments and effects on the audio thread, and the contract suite checks each one: notes start on time, and nothing allocates (or, on Linux, makes a system call) while it renders.
- OxiGuitar can make sound: audio-device plugins for PipeWire and ALSA (Linux), WASAPI (Windows) and Core Audio (macOS), in the basic plugins, and `oxiguitar-cli play FILE`, which plays a score from the terminal (from a bar, looping bars, at 25 to 200 % speed, with the count-in and the metronome) through the installed instruments. The instrument that plays real sounds, the SoundFont plugin, comes next; until then nothing installed plays a score.
- The SoundFont plugin (M4 slice 3, in the basic plugins): it plays every track with a SoundFont 2 sound set through rustysynth, the one in your `soundfonts` folder (beside `plugins`) or else the largest your system has, each string of a guitar on a channel of its own, every note within 0.15 ms of its time. On Debian, Ubuntu and Fedora the `oxiguitar-plugins-basic` package now recommends a General MIDI sound set (`fluid-soundfont-gm`). It plays SoundFont 3 files too (decoded once and kept in its cache folder) and DLS files, so Windows' and macOS's own sets play out of the box. Its settings window (Tools → Plugins…, SoundFont, Settings…) picks a set for guitars, basses, drums and everything else. The first time it plays with only your system's sets, the footer says so, once, with a link to the manual's new Better sounds page.
- The SoundFont plugin plays the effects: bends, the whammy bar and slides as pitch bend on their string, vibrato, hammer-ons and pull-offs carrying on the ringing string, palm mutes and dead notes damped, harmonics (with General MIDI's guitar harmonics on clean guitars), slap and pop on basses, swells and fades.
- `oxiguitar-cli play FILE --wav OUT` plays a score into a WAV file instead of a sound card.
- **The player in the window** (M4 slice 4): the Player tab plays the open score from the caret (Space, as in Guitar Pro 8), plays the selection and stops at its end, pauses (the caret stays on the beat heard), stops (the caret goes back where playing began), rewinds, loops the selection or the whole song, counts in a bar, clicks a metronome, plays at 25 to 200 % without changing pitch, and has a master level and the choice of output (kept for next time). Ctrl + Left and Right move a bar. The mixer in each Tracks row (volume, pan, mute, solo) changes the sound as it plays, and the track overview's playhead follows it. Sounds are made ready when a file opens, so Play doesn't wait. While the score plays it can't be edited: pause it to edit (Mateus, 25 Oct 2026). With no instrument, no sound set or no audio output, the controls are greyed out and the footer says what to get.
- **The playback cursor**: a line moving with the sound and the beat being heard boxed, in blue, computed from the sound card's clock on every frame the screen shows; the page turns to keep it in sight. Paused, it stays with the caret. A click on a track's overview moves the playback there. The **visual metronome** flashes on each beat, brighter on the bar's first.
- The manual's **Hear it** page: a band, bends, strums and drums as OxiGuitar plays them with good free sound sets; README shows them, with screenshots (Mateus, 26 Oct 2026).
- The manual's **Playing a score** page, and the rest of **Better sounds**: choosing a set for each instrument, and FreePats' electric guitars (CC0) as the first recorded guitars to get, with the raw DI bank for the amp modelling to come. The listening workflow renders the reference songs with each of those banks too.
- Plugin interface 1.3 gains the `cpu` condition: a plugin file can name the processor features its code needs (`avx2`, `fma`…), so a faster build ships beside a plain one of the same plugin; a processor without them uses the plain one, and where both can run the faster is used. Only manifests asking for 1.3 may use it, so no older OxiGuitar ever loads such a build blindly.
- The engine limits its output to −1 dBFS, without adding latency, so loud songs no longer clip; the usual master level is about +6 dB, in the window and in `oxiguitar-cli play`.
- The SDK's `Piece::pitch`: the whole array of pitch points, so an instrument can follow a note's curve from one call to the next.
- Help → About asks for donations: a **Donate with PayPal** button, which opens the page in your browser, and a QR code (Mateus, 25 Oct 2026). OxiGuitar still connects nowhere itself: the browser does, and only when you click.

### Changed

- Releases attach one zip of our plugins for each system (and the `oxiguitar-plugins-basic` .deb and .rpm) instead of every plugin as a file of its own, and the release notes open with which two files each system needs (Mateus, 21 Oct 2026).
- OxiGuitar downloads nothing, not even at your request: better sound sets (from the player, M4), models and plugins are files you put in a folder, and the manual says what to get and where (Mateus, 21 Oct 2026). The plans for a download button for SoundFonts are dropped.
- Building OxiGuitar needs Rust 1.99, from rustup rather than a distribution's package (Mateus, 24 Oct 2026). Plugins built with the SDK of v0.5.0 still need only 1.97.

## [0.5.0] - 2026-10-21

Milestone M3 (the editor) is complete: OxiGuitar edits everything TuxGuitar does, and more, and saves as .gp and .gp5. Plugin interface 1.2 is frozen with this release.

### Added

- Writing Guitar Pro 5 files (.gp5; M3 slice 7): the Guitar Pro 5 plugin now writes as well as reads (plugin interface 1.2), and Save and Save As… write .gp5, so a .gp5 file is saved as itself. Version 5.10, which Guitar Pro 5 and every later version, and TuxGuitar, open. What it can't hold is named with the first bar and track, as for .gp (FMT-3): extra staves and more than two voices, tuplets beyond the common ones, double dots, free time, section letters, tempo names and gradual tempos, left-hand tapping, text beyond 255 characters or Windows-1252, and more. Drums, tracks without strings and the second round trip are exact. Over the corpus, all 104 files are written and read back equal or with their loss named: 96 exactly and 8 with named losses, and every Guitar Pro 5 file of it comes back exactly (`cargo test -p oxiguitar-formats --test gp5_round_trip`). The editing gates run for .gp5 too, and `fixtures/guitar-pro-check/` holds every reference song as .gp5 as well as .gp, for checking in Guitar Pro.
- Effects (M3 slice 6): every effect of Guitar Pro's tablature (TAB-1) from its key and the palette's Effects group, on the note on the caret's string or the caret's beat, or on every note or beat selected; pressed again, it comes off. Guitar Pro 8's keys (X dead note, O ghost, ; and : accents, ! staccato, H hammer-on, S legato slide, V vibrato, P and Shift + P palm mute, I let ring, Y and Ctrl + Alt + Y harmonics, N trill, " tremolo picking, ) and $ tapping and slap, ( left-hand tapping, < fade in, G and Ctrl + Alt + G grace notes, Ctrl + D and Ctrl + U brushes, Shift + D and Shift + U pick strokes, Ctrl + Alt + W wide vibrato), and ours: T tapping, Alt + S shift slide, Shift + S slide out downwards, Alt + P pinch harmonic, Alt + T tapped harmonic (Mateus, 20 Oct 2026). Effects with a value start at a default: a trill with the next fret up in sixteenths, tremolo picking in thirty-seconds, a brush over a sixteenth, harmonics 12 up; grace notes are thirty-seconds. The palette's dynamics set the beat's dynamic. The tools light up for the caret's note and beat, and the palette's tools beyond TAB-1 say they come in M5. Every effect is held to the editing gates: random runs undo to the original, and saved as .gp read back equal.
- The bend editor (B, or the palette's Bend) and the whammy bar's (Ctrl + Alt + V): a type (Bend, Bend and release, Release, Prebend…; Dive, Dip, Return…), a pitch from ¼ tone to 3 tones, and the curve's points dragged on a grid of twelfths of the note by quarter tones, in the shape .gp files hold.
- The palette's Raise and Lower by a Semitone, Multiple Ties and Section tools work.
- Chord diagrams (M3 slice 6): the chord dialog (A, the palette's Chord and Chords, Edit → Chord…) with Guitar Pro 8's builder (root, type, extension, alterations, bass), the name it makes, and the ways to play the chord on the track's strings, easiest first; a grid to place notes, which names the chord they make; the track's chords to pick again. On a rest, a chord puts its notes in. The Inspector shows the beat's chord.
- Text above a beat (Shift + T, the palette's Text, Edit → Text…).
- The Song tab, beside the Inspector (M3 slice 6): the score's title, artist, subtitle, album, words, music, copyright, transcriber, notices and instructions, in Guitar Pro 8's order, each set as one step to undo.
- The palette's search field (Ctrl + F): only the tools whose names hold the words typed.
- Lyrics typed on the page, as in MuseScore (Mateus, 21 Oct 2026): Ctrl + T on a note opens a field under it; Space and hyphen go to the next note, Backspace in an empty field to the one before, Up and Down to another verse (five, as Guitar Pro), Enter or Escape end. Each syllable is one step to undo, and the lyrics stay as Guitar Pro writes them.
- The Inspector shows and changes the note on the caret's string and its beat (M3 slice 6): its effects as tickboxes, and the values the keys start at a default: accent, slides in and out, harmonic and its interval, trill speed and fret, left- and right-hand fingering, dynamic, tremolo speed, grace note, brush and its speed, pick stroke, tapping, slapping or popping; Edit… opens the bend and whammy-bar editor. Each change is one step to undo, and every one is in the editing gates.
- Tracks (M3 slice 5): a right-click on a track's name gives its menu, with Properties…, Transpose…, Add Track, Duplicate, Move Up, Move Down and Delete… (after a question). The track dialog (also Edit → Track Properties…) sets the name and short name, instrument, strings (3 to 10), tuning as a key and a pattern (Standard, Drop, Open D style, Open G style) or any notes, capo and frets, as one change; changing the strings keeps the notes' pitches or their frets, and a question says how many notes no string can play before leaving them out. Tunings are named compactly at the top of the page ("Tuning: Drop D"). Shown tracks stay shown when tracks are added, deleted or moved.
- Transposition (M3 slice 5), by semitones or by steps of the key, keeping the fingering or finding new frets near the old ones: the selection or the caret's beat (right-click on the page, or Edit → Transpose Selection…), a track (its menu), or every track with its key signatures (Tools → Transpose…). Drum tracks are never transposed.
- A right-click on the page gives the selection's commands: Transpose…, Bar…, Track Properties…, Cut, Copy and Paste. Outside the selection it first moves the caret there.
- Only the caret's voice is drawn in full ink; the other voices are greyed, on screen only (Mateus, 20 Oct 2026).
- The Inspector shows the caret's bar: for each voice, how many beats it holds against the time signature, in the signature's own unit ("3½ of 4"), whether it is full, short or too long and by how much, and how many beats were entered; and on which beat the caret's beat starts (Mateus, 20 Oct 2026). The Inspector now starts open.
- A double-click on a time signature opens the Bar dialog for its bar.
- Copy, cut and paste (M3 slice 4), OxiGuitar's own: beats copy within a voice and bars across tracks, Ctrl + V inserts at the caret, and Special Paste (Ctrl + Shift + V) pastes several times or replaces. Between drum and pitched tracks only the rhythm carries over. Edit → Go to Section moves the caret to a section.
- Bars and tuplets (M3 slice 4): Insert inserts a bar and Ctrl + Delete deletes bars; `[` and `]` open and close repeats, `|` puts a bar in free time, `/` makes triplets, and Custom N-tuplet takes any grouping. The Bar dialog (Ctrl + T, Ctrl + K, D, or the palette's bar tools) sets a bar's time and key signature, clef, tempo, feel, repeats with a count, alternate endings, section, directions, double bar line and free time as one change; signatures, clefs and feel hold until the next change.
- More note entry (M3 slice 3): on the standard staff a click gives the caret a line or space, Up and Down move it, and Enter puts a note there in the bar's key (on a guitar, on the string where its fret is lowest, nearest the caret's). File → New (Ctrl + N) starts a score of one bar with a steel-string guitar, and Right at the end of a score adds a bar. Alt + 1 to 4 move the beat to another voice, Ctrl + Shift + Delete clears beats, and the Edit menu gains Insert Beat, Delete Beats, Clear Beats, Clear Bar, Move Beat Left and Right, Move Beat to Voice and Remove Unused Voices.
- Entering notes (M3 slice 3), with Guitar Pro 8's keys: 0 to 9 put a fret on the caret's string (two digits in a row make one fret), R a rest, − and + a longer or shorter note, Shift + . and Ctrl + . one or two dots, L and Shift + L ties, Backspace deletes a note, Shift + Delete a beat, Ctrl + Insert inserts one, Alt + Shift + Up and Down move a note a semitone, Alt + Up and Down to the next string at the same pitch. After a short voice's last beat the caret has one more place, where typing adds a beat; typing in a voice the bar doesn't have starts it. The palette's note values, Rest, dots and Tie work and show the caret's beat. Every edit is one undoable change; tied notes follow the note they continue. Gates: random runs of edits over every fixture undo to the original and redo to the end, the edited score saved as .gp reads back equal, and a typed note shows on screen within 100 ms on the 300-bar band song (27 ms here). The manual's Editing page has a new section, Entering notes.
- Writing Guitar Pro 7 and 8 files (.gp), the editor's save format (M3 slice 2): the Guitar Pro 7–8 plugin now writes as well as reads, in the shape Guitar Pro 7.6 saves, claiming no particular version. Every track gets a sound from Guitar Pro's own library, drum tracks Guitar Pro's drum kit, and every chord diagram its chord spelled out from its name, which Guitar Pro needs. What a .gp file can't hold is named, with the first bar and track where it happens (FMT-3). A .gp file read and written comes back exactly; in the corpus, 50 of 104 files of every Guitar Pro version come back exactly and the rest name their losses, chiefly different dynamics on the notes of one beat (Guitar Pro 7 has one per beat).
- File → Save (Ctrl + S) and Save As… (Ctrl + Shift + S), and Save on the toolbar. Save keeps a file's own format unless that format can't hold everything in the score, or no installed plugin writes it; then the score is saved beside it as .gp, the fullest format OxiGuitar writes, after asking (Mateus, 19 Oct 2026). Before writing a file that loses part of the score, a question lists what, with the first bar and track (FMT-3), and, when the file the score came from is written over, what OxiGuitar couldn't keep when it opened it (FMT-2). Opening another file, quitting or closing the window with unsaved changes asks whether to save them. The window's title shows the file's name, marked while there are unsaved changes. The manual has a new page, Saving files.
- Plugin interface 1.2 (M3 slice 2), frozen with v0.5: the score version 2, which grows by extensions at the end of a list on each part instead of new versions (free time is the first); the editor's selection for plugins (`Event::Selection2`: the caret with its voice and string, beats of one voice, bars across tracks); tools that plugins add to the Tools menu (manifest `tools`); and changes plugins make to the score (`Host::score2` with its revision, `Host::apply`), each one step the user can undo, refused if the score changed in between. Plugins built for 1.0 and 1.1 keep working: they get version 1 and the old selection, and what version 1 can't hold is named among a file's losses. The SDK adds `FormatReader2`, `FormatWriter2` and `Tool`; the plugin guide has a new page, Tools and changes to the score. The Guitar Pro 7–8 plugin moves to 1.2.
- Bars in free time: read from and written to Guitar Pro 7–8 files, and never marked as bars that don't add up.
- Other programs open the .gp files OxiGuitar writes as it means them: on every pull request that touches the formats, alphaTab reads every fixture we write beat by beat as we do, and MuseScore 4 opens each and finds the same tracks, bars and notes (`.github/workflows/interop.yml`). Over the corpus, alphaTab reads all 104 files as we do, and MuseScore 4.7.5 the 97 it can open the originals of. For them, notes of tracks without strings now carry their pitch the way Guitar Pro 6 wrote it too, a bar with no beats is written with no voice, and a slide from a voice's last note, which has nothing to slide to and makes MuseScore crash, is left out as a named loss.
- `oxiguitar-cli convert FILE NEW-FILE`: reads a file and writes it in the format the new file's extension names (.gp), printing its losses. The test builds carry every reference song converted, the artifact "guitar-pro-check", for checking in Guitar Pro.
- The palette's voice buttons (1 to 4) work and show which voice the caret is in. With a single track on the page, Ctrl + Up and Ctrl + Down show the previous or next track of the song in its place, as Guitar Pro's single-track view does (Mateus's check of slice 1, 19 Oct 2026).
- `fixtures/guitar-pro-7.6/`: ten reference songs as Guitar Pro 7.6 saves them, and a test that reads each back against our original: every note, beat, effect and bar survives; Guitar Pro drops chord diagrams without a spelled-out chord and tempo text, and adds its own sounds and mixer settings (lessons for the .gp writer).

- The caret and the selection on the page (M3 slice 1): a click in the music or Guitar Pro 8's keys move a caret drawn over the page (the beat across its staves, and its string framed on the tablature); Shift selects, Ctrl + A selects all; the page scrolls to keep the caret in view; plugins that listen hear every move. The Edit menu (Undo, Redo, Select All) and the toolbar's Undo and Redo work: Tools → Infer Key Signatures is now a change you can undo. Bars that don't add up are laid in red on screen (not in a PDF), the footer says how many and where the first is, and Tools → Next Bar That Doesn't Add Up (F4) walks through them. The manual has a new page, Editing.
- The editor's foundations (M3 slice 1), without a window yet: `oxiguitar-edit`, with the caret and its moves as Guitar Pro 8's cursor makes them (beat by beat across bar lines, string by string, Home, Ctrl + Home and Ctrl + End, Tab to the next staff, another track keeping the same moment, another voice likewise), selections (a run of beats in one voice, or whole bars across tracks), edit commands with unlimited undo and redo that copy only the parts of the score they change, and the check for bars that don't add up: every bar when a file opens, then only the bars an edit touches. In the corpus, 231 of 83,721 staff bars don't add up, in 20 of 104 files, checked in about 60 ms. The engraver now also says where every staff, bar, beat and string is drawn, and lays a translucent red under the bars it is asked to mark (never in a PDF).

### Fixed

- Right-click on a track → Properties, Transpose or Delete crashed the app on Windows: the command now runs after the menu has closed (issue #102). Edit → Delete Track… is added.
- The Inspector counts a voice as Guitar Pro 8 does: "1.5/4", green when the bar is full and red when short or too long, and lists "notes and rests" entered instead of "beats" (issue #104).
- A selected rest's Dynamic drop-down filled the Inspector; it is a normal drop-down again (issue #105).
- Guitar Pro 3, 4 and 5 files: a track's volume and pan were read on the wrong scale (they run 0 to 16, not 0 to 127), brush strokes were read one speed too fast (a 16th was read as an 8th), and mute and solo of a Guitar Pro 5 track were not read (found by the .gp5 writer's round trips, 21 Oct 2026). (alphaTab reads the brush speeds one step shorter than Guitar Pro 5 writes them.)
- A file holding a bend at the very end of the possible range no longer stops OxiGuitar when it is saved as .gp (found by fuzzing, 21 Oct 2026).

- Pasting bars from a track without strings (a piano) into one with strings, or the other way, no longer keeps notes the track can't hold: saved as .gp, they came back on another string or as other notes (found by the editing gates, 21 Oct 2026).

- .gp files OxiGuitar writes show the staff at the right octave in Guitar Pro: Guitar Pro numbers octaves from MIDI 0 (MIDI 60 is C5), one above scientific pitch, and draws the staff from the written pitch, which was an octave low (Mateus's check in Guitar Pro 7.6, 20 Oct 2026).
- Tracks without strings (pianos, violins, voices) in .gp files OxiGuitar writes no longer show a tuning of six Cs and frets of −2147483648 in Guitar Pro: they get Guitar Pro's own default tunings and every note a string and fret, as Guitar Pro 7.6 writes them. Reading Guitar Pro 7–8 files, such instruments shown without tablature are read without strings; shown with tablature, they keep them.

### Changed

- Lyrics follow Guitar Pro's syntax on the page: each space or hyphen after the first leaves a note without a syllable (files that use several spaces for held notes now show them as Guitar Pro does), a plus joins two words on one note, and text in square brackets isn't drawn.

- Dynamics are hidden on the page by default (View → Dynamics; Mateus, 20 Oct 2026: they clutter the page).
- Ctrl + T no longer opens the Bar dialog: it types lyrics (Mateus, 21 Oct 2026). Ctrl + K, Ctrl + /, D, Shift + Insert and a double-click on a time signature still open it.
- PDFs, from the window and from `oxiguitar-cli render`, are drawn in pure black on white, with no grey or colour (Mateus, 20 Oct 2026).
- The .gp writer keeps a slide from a voice's last note to no note, as players slide off a note to nothing (Mateus, 20 Oct 2026); it used to leave it out as a loss, because MuseScore 4 crashes on it. The MuseScore check now leaves such files out and names MuseScore's bug.
- The .gp writer marks the note a hammer-on or pull-off goes to (`HopoDestination`), as Guitar Pro does: Guitar Pro 7.6 drew two arcs over each without it (Mateus's check, 20 Oct 2026).
- Each reference song says what it tests in its score information (Instructions), and `fixtures/guitar-pro-check/` keeps what the .gp writer makes of every reference song and of the test song in every format, for anyone to check in Guitar Pro or other programs (`CONTRIBUTING.md`, "Checking what OxiGuitar writes"; `scripts/guitar-pro-check.sh` writes them, a test keeps them current).
- Guitar Pro 6, 7 and 8 files: voices keep their places. An unused voice before a used one is read as an empty voice instead of the next one moving up into its place (voice 3 stays voice 3, stems down), and written as no voice; the .gp writer no longer names that as a loss. One bar of the corpus changes (Flor de Lis).
- Guitar Pro 7 and 8 files: an open string in a chord diagram that starts above the first fret is read as open, not at the diagram's first fret, and a diagram Guitar Pro is told to hide is read as a chord name only.
- A click on a track's name selects the track for the editor instead of showing it alone; a track is shown while its clef or TAB button is on (Mateus, 19 Oct 2026).
- The arrow keys, Home and End move the caret once a score is open; Page Up, Page Down and Space still scroll.
- The palette leaves out Guitar Pro 8's Automation group, its Timer and both its stem-direction tools: OxiGuitar draws stems by voice only, odd voices up and even voices down (Mateus, 19 Oct 2026). 124 tools remain, in five groups.

## [0.2.0] - 2026-10-19

Milestone M2 (the plugin system and the window shell) is complete. OxiGuitar is now a small core with plugins: every file format is a plugin, and the program alone opens nothing, so install the basic plugins beside it (the user manual's "Installing"). Plugin interface 1 is frozen from this release: plugins built for it keep loading in later versions. Writing your own plugin: the plugin developer guide (https://mateusrdp.github.io/oxiguitar/plugin-guide/), its template, and the SDK (`oxiguitar-plugin`, taken from this repository at the tag `v0.2.0`). The window shows where the editor and the player are going: the editor's palette and each track's mixer, greyed out until they arrive.

### Added

- A plugin that fails is withdrawn for the rest of the session, and OxiGuitar carries on as if it weren't installed (Mateus, 19 Oct 2026): a plugin that can't start, crashes, or breaks the interface's contract (an answer that can't be read or wasn't asked for, tab contents that can't be shown) loses its formats, tabs, services, instruments and events; a file it would have read goes to the next plugin that recognises it, and a service is chosen again among the others. The footer says so once, as an error, its tabs leave the window, and the plugin manager shows it as stopped working, and why. An error a plugin answers with is not a failure: a widget event it refuses is a warning in the footer, and the tab keeps its contents.
- The plugin developer guide (M2 slice 7), `docs/plugins/`, published beside the user manual at https://mateusrdp.github.io/oxiguitar/plugin-guide/: what a plugin is and isn't, the `.oxp` file and its manifest key by key, the SDK, formats (signatures, untrusted data, the score, import logs, losses), tabs (every widget, the canvas's display list, the pointer), events and the open score, services, instruments, settings, testing with `cargo test`, `oxiguitar-plugin-test` and `oxiguitar-cli`, building for every system, where users put the file, and the interface's versions. Its examples are the template's own code.
- The template plugin, `docs/plugins/template/`, to copy: a crate of its own that reads and writes a small text tab format (`.extab`), adds a Statistics tab in the right area (the notes on each string of a track, as a small chart to click; a toggle remembered in settings.json; score events), and a `note-names` service; it takes the SDK and the contract suite from this repository at the release's tag; its `cargo test` runs the contract suite on its `.oxp` file, and its GitHub workflow builds the file for all six targets and attaches them to a release. CI builds a plugin from it the guide's way on Linux, Windows and macOS, as part of `ci-success`.
- The window shows what's coming (M2 slice 6). The left panel holds the editor's palette, open from the start: every tool of Guitar Pro 8's editing palette, 132 in its six groups (voices and modes, bar, note, effects, notation, automation), each as an icon drawn by our renderer from Bravura's symbols, the interface font, lines and curves, centred on its ink, greyed out until the editor with a tooltip giving its name. Groups fold away with a click on their heading. Each track's row in the Tracks tab gains its mixer: mute and solo buttons drawn like the notation buttons, a volume slider and a pan knob, showing what the file sets, greyed out until an output plugin is installed.

- The test builds (Actions → Test builds) carry the test plugin apart, `oxiguitar-test-plugin-<system>`, with a README saying where to put it, for trying plugin tabs and events by hand.
- `debian/`: both packages, `oxiguitar` and `oxiguitar-plugins-basic`, built the way Debian builds them (dh-cargo, `dpkg-buildpackage`, `-dbgsym` packages), in sid with no network, by the Debian workflow, which also runs lintian on them and installs them into a clean sid. The source is `scripts/debian/source.sh`'s: HEAD without our Noto Sans, which comes from `fonts-noto-core` (`Built-Using`), plus the crates in a vendor component until Debian has them all (`docs/debian.md`).
- Manual pages for `oxiguitar` and `oxiguitar-cli` (`assets/linux/man/`), installed by the .deb and .rpm. Each .deb gains a Debian-format `changelog.gz` and `md5sums`, and the release workflow runs lintian from Debian sid on every .deb (`scripts/package/lintian.sh`): errors and warnings fail the release, but for the two tags about the contact being the issue tracker.
- The crates against Debian (`scripts/debian/crate-audit.py`, the Debian workflow): every crate the Linux programs and the basic plugins are built from, both builds and both processors, checked against the `librust-*-dev` packages of Debian unstable, weekly and on every change to `Cargo.lock`. The report is the run's summary; it fails nothing.
- The core and the basic plugins are packaged apart (M2 slice 5). No core package holds a plugin any more: the .deb and .rpm (both builds), the AppImages, the Windows zips and the .dmg are the program alone, and the core Suggests `oxiguitar-plugins-basic` (.deb and .rpm, into `/usr/lib/oxiguitar/plugins/`, for either Linux build). Every system also gets `OxiGuitar-plugins-basic-VERSION-SYSTEM-ARCH.zip`, the plugins with a README naming the plugin folders, and every plugin is attached to the release on its own for every target (`oxiguitar-gp5-VERSION-linux-x86_64.oxp` …). The release tests that each core package alone opens nothing and opens a Guitar Pro file once the plugins are added, and the draft release checks it has every package before it is made. Manual: "Installing" has the plugins.
- Two Linux builds (M2 slice 4): the Wayland build, the default and the main one, as the packages `oxiguitar` and `OxiGuitar-….AppImage`, and the X11 build, deprecated from the start, as `oxiguitar-x11` (which Provides, Conflicts with and Replaces `oxiguitar`) and `OxiGuitar-x11-….AppImage`. Each carries only its own display system's code (`oxiguitar-app` features `wayland` and `x11`; CI checks it with `scripts/check-display-crates.sh`). Wayland comes first (Mateus, 19 Oct 2026; ADR 0009): Slint is pinned to 1.17.1, Debian unstable's, because Slint 1.18's clipboard always carries X11 code and goes through XWayland on GNOME, while 1.17.1 uses the window's own Wayland connection; the Wayland build holds no X11 crate at all. A build started in a session it can't use says which build to install instead. Plugins' display conditions follow the build. NET-5 and the package tests start the Wayland build in a headless Weston (`scripts/package/in-wayland.sh`).
- The plugin manager says plainly when a restart is needed: a plugin can't be unloaded while OxiGuitar runs, so a plugin unticked while in use is marked as staying in use until OxiGuitar restarts, the window shows "Restart OxiGuitar to apply these changes" while any change waits, and the footer says it too.
- The plugin manager (M2 slice 3), part of the program: **Tools → Plugins…** opens a window of its own listing every plugin file in the plugin folders, with its name, version, folder and file, and what became of it (loaded, not loaded yet, disabled, not used because another file holds the same plugin, or why it can't be used). A tickbox enables or disables each plugin from the next start, written to `disabled` in settings.json. It only lists and switches: it never downloads, copies, installs or removes a file. `oxiguitar --safe-mode` starts with no plugin used at all, while the manager still lists them, and Help → About lists the plugin folders in the order they are searched.
- Plugins' tabs in the window (M2 slice 3): each plugin tab joins the panel its manifest names, after OxiGuitar's own, and shows the plugin's widgets drawn with the window's own buttons, tickboxes, sliders, fields, drop-downs and lists, and its canvases drawn by our renderer at the screen's pixel density, as large as the room allows, following Dark Interface. A thread of their own asks the plugins and draws the canvases, so the window never waits for a plugin, and drags a plugin hasn't answered yet are merged. The app tells plugins when a score is opened or changed (a tool), and hands the open score to plugins that ask, shared rather than copied.
- Plugin tabs and pushed events (M2 slice 3; plugin interface 1.1, added at the end of every enum, so 1.0 plugins keep working). A plugin declares tabs in its manifest (an id, a title, one of the window's four areas) and fills them with standard widgets (labels, buttons, toggles, sliders, fields, drop-downs, lists) that the core draws in its own style, plus canvases it draws itself with a display list (lines, rectangles, paths, text placed with the core's fonts, colours by role) and receives pointer events on in its own units. Contents the core can't show are refused with a sentence saying why. A plugin subscribes to events (score opened, changed or closed; selection; playback position); the host pushes them in order on a thread of its own that sleeps until there is something to deliver, so nothing polls, and a slow plugin gets the latest position rather than a backlog. Plugins can ask for the open score and for their tab to be redrawn. The SDK gains `Tab` and `Plugin::tab`/`event`, `Host::score`/`redraw`, and `check` verifies every tab's contents; the contract suite checks tabs, widgets, canvases and events through a plugin's file, and the test plugin has two tabs and every event. `oxiguitar-display`'s `wire` feature turns a canvas into the core's display list, and the fuzz target `plugin_tab` draws any answer a plugin could give.
- The Guitar Pro format plugins (M2): `gp3.oxp`, `gp4.oxp`, `gp5.oxp`, `gpx.oxp` and `gp.oxp`, one per format, each a thin crate over `oxiguitar-formats` carrying only its own reader (from 475 KB for Guitar Pro 3 to 796 KB for Guitar Pro 7–8, which alone holds the ZIP code). Each recognises its files from the signatures in its manifest, without being loaded. They read every Guitar Pro file exactly as the readers did inside the program: all 159 files of the fixtures, the references and the private corpus, score and import log, byte for byte.
- `scripts/build-plugins.sh` builds our plugins, each on its own, and puts them where a build from source looks for them (`target/lib/oxiguitar/plugins/` on Linux, `target/PlugIns/` on macOS, `plugins\` beside the program on Windows). The test builds of develop carry the five plugins.
- A file no installed plugin recognises is refused with a sentence that says what to do: a bug report when a plugin declares its extension but doesn't recognise it, a feature request otherwise, both at the issue tracker; with no plugin at all, where to get them. A plugin that would open it but is disabled or can't be used says so.
- Tests through the plugins' files (`oxiguitar-plugin-test`'s `ours`): the contract for all five, each reading only its own format, every file read exactly as in-process, the refusals. A fuzz target for the plugins' side of the interface (`plugin_dispatch`), and clippy on each reader alone in CI. The six-hour fuzzing run per reader found nothing (18 Oct 2026, `docs/testing.md`).
- Plugins load (M2, ADR 0008). The SDK for plugin authors, `oxiguitar-plugin` (MIT OR Apache-2.0): a plugin implements `Plugin` and the traits for what it contributes (`FormatReader`, `FormatWriter`, `Service`), writes `manifest.json`, and calls `export_plugin!`, which puts the manifest in the `oxg_manifest` section and exports the entry symbol; plugin authors write no `unsafe`. A panic in a plugin is caught and reported as an error, and the plugin goes on working. `cargo test` checks the manifest against the plugin (unknown keys, declared formats and services that aren't implemented, the version).
- The plugin host in `oxiguitar-host`: at start it reads every plugin's manifest with the `object` crate, which reads only the manifest's section (30 manifests in about 1 ms), and loads nothing. From the manifests it knows the formats that can be opened and saved and recognises a file by its signatures, offers instruments by the instrument classes they play, and finds services. A plugin is loaded the first time one of its contributions is used, and never unloaded. Services are chosen by their conditions (system, processor, display system), their priority and whether their probe says they work here, unless settings.json pins one (`services`); `disabled` in settings.json keeps plugins from loading; of several files holding the same plugin, the highest version wins (then the earlier folder). Plugins send footer messages, keep their own settings under their id in settings.json, and call services through the host. The footer names the plugins found and every plugin file that can't be used, and why (damaged, another system's, a newer interface).
- The plugin contract suite, `oxiguitar-plugin-test` (a library, a program for plugin authors, and the tests): builds a plugin as an `.oxp` file and checks it through the host (manifest read without loading, it starts, missing contributions are "not found", damaged input and an empty score never crash it, every service answers its probe). A test plugin (`plugins/test`, never shipped) runs every part of the interface end to end on every system CI tests, including errors, panics and a plugin calling a service through the host. A test checks that `unsafe` code is allowed only in the host's loader and the SDK's export glue, and CI's speed budget now includes reading 30 plugin manifests (under 10 ms).
- The plugin interface, `oxiguitar-plugin-api` (M2, ADR 0008), under MIT OR Apache-2.0 so plugins may use any GPL-compatible licence (Mateus, 18 Oct 2026): the two C tables a plugin and the host exchange, the messages that cross them (encoded with postcard, each enum's variant positions pinned by a test), the manifest (JSON in the `oxg_manifest` section, read without loading code; unknown keys ignored so newer plugins load in older hosts), format signatures that recognise a file from its bytes or its ZIP members, instrument classes for every General MIDI program, and the score as plugins see it (version 1, a mirror of the model with its encoding pinned). `oxiguitar-model`'s `wire` feature converts between the two: every fixture, visual reference and corpus file crosses without loss.

- ADR 0007: macOS "open document" events (a double-click in Finder, Open With, a drop on the Dock icon) wait for winit or Slint to report them, the same way Wayland drops do (ADR 0006); CONTRIBUTING.md lists it under "Known platform gaps". CONTRIBUTING.md gains "Design principles": no polling ever, no hacks, speed, elegance.
- The .deb's Maintainer field points to the GitHub issue tracker by decision, never to a personal address.
- The window takes its final shape (M2): a toolbar of sections under the menus (File: Open, Save, Export PDF; Edit: Undo, Redo: only what is clicked often), four tabbed areas around the page (top: Player; bottom: Tracks, Mixer; left: Palette; right: Inspector) that collapse to their tab strip, resize, and hide from View → Panels (F7 left, F8 bottom), and a footer line with the latest message that expands into every message of the session. The player's controls (rewind, play, play selection, pause, stop, count-in, loop, metronome) and its output choice are in the top area, greyed out until an output plugin is installed. Tabs that wait for the editor or the player show what they will hold. Our own icons, in `assets/icons/ui/`.
- On launch the app makes sure its folders exist: on Linux, following the freedesktop XDG convention, `settings.json` (created as `{}`) in `~/.config/oxiguitar/` and the `plugins` folder in `~/.local/share/oxiguitar/`; on macOS both in `~/Library/Application Support/OxiGuitar/`, on Windows in `%APPDATA%\OxiGuitar\` (`OXIGUITAR_HOME` puts everything in one folder). It looks for plugin files (`.oxp`) in the user's and the system's plugin folders (or those `plugin_folders` lists in settings.json), and says in the footer when no output plugin, or no plugin that reads and writes files, is installed, with where to get them. New crate `oxiguitar-host`.
- The View menu remembers its settings in settings.json (`view`: dark interface, dark page, dynamics, layout, paper). A new View → Dark Interface tick switches the window's own colours; the interface is dark by default and the page white.
- Manual: "The window" and "Settings and plugins".

### Changed

- The footer shows errors and warnings only; it isn't a log (Mateus, 19 Oct 2026). The list of plugins found, disabled or replaced plugin files, folders created, tools' reports, "Exported" and plugins' `Level::Info` messages no longer appear there.
- No Mixer tab: the mixer's controls sit in each track's row of the Tracks tab (Mateus, 19 Oct 2026). A row is now the track's name, mute, solo, volume, pan, then TAB and standard notation, then an overview of the track across the song, like a waveform of how much it plays in each bar, with a placeholder for the playback position; the number and the string count are gone. The left panel starts open, with the palette.
- The score's tiles sit on whole device pixels, so no faint line shows between them (it did with Slint 1.17 when the page or the scroll position fell between two pixels).

- Over the page, the mouse wheel now scrolls and Shift + wheel zooms the score around the pointer (Mateus, 18 Oct 2026; it was the other way round). Ctrl + wheel still zooms the interface.

- The plan, amended again (Mateus, 18 Oct 2026; ADR 0008, "Amendments"): the plugin manager is part of the core, not a plugin, and opens only from Tools → Plugins as a separate window. It lists every plugin file in the plugin folders with its version, folder and state, and enables or disables it from the next start; it doesn't install, remove, download or copy anything, and draws no settings forms. The app makes no distinction between our plugins and others' anywhere; the privacy promises, which cover only what we publish, are stated in the README and the manual. M2's slice 3 builds plugin tabs and events pushed to plugins, then the manager.
- The app and `oxiguitar-cli` open files only through format plugins; the core no longer reads any format itself and no longer depends on `oxiguitar-formats`. With no plugin installed, nothing opens. `oxiguitar-cli` uses the app's plugin folders and settings.json, read only (it creates and saves nothing), and `info` and `detect` name the plugin that read the file (the format's name comes from the plugin, so it no longer shows the minor version, such as 5.10). File → Open's filter lists the extensions the installed plugins read. Guitar Pro 1–2 files, which no plugin reads, are refused like any other file nothing recognises.
- `oxiguitar-formats` has one Cargo feature per reader (`gp3`, `gp4`, `gp5`, `gpx`, `gp`, all on by default) and a `plugin` feature with what the format plugins share. The Guitar Pro 3–5 reader leaves out other versions' code when their feature is off, and refuses a header whose version number doesn't match its own ("5.10", not "50.1"). Formats without a reader are now plainly "not supported" (the `NeedsPlugin` error is gone).
- `oxiguitar-cli manifest` became an example of `oxiguitar-formats` (`cargo run -p oxiguitar-formats --example corpus_manifest -- FOLDER…`), since it describes files by the readers' own detection; its output is unchanged.
- The speed budget reads its score through the Guitar Pro 7–8 plugin and holds the first run, which loads the plugin, to the budget as well; the visual references are read through it too. CI's tests run with default features (with `--all-features`, two plugin crates in one test program would both export the entry symbol), and NET-5 runs with our plugins installed.
- The plan, amended (Mateus, 18 Oct 2026; ADR 0008, "Amendments"): PDF export stays in the core as a feature of the viewer, and Infer Key Signatures as a feature of the editor, so M2's slice 2 (making them plugins) is dropped; other tools and other exports are still plugins. The AppImage will come with a zip of the basic plugins beside it, like the Windows zip and the .dmg. The core will recognise no file format itself: what it opens is what the installed plugins recognise, and a file none recognises is refused with a request for a feature, or for a bug report when an installed plugin declares its extension.
- The app and plugins share one copy of settings.json, so neither overwrites the other's keys. A settings.json that couldn't be read at start is no longer overwritten when the View menu changes: it stays as it is until it is fixed.
- cargo-deny accepts RUSTSEC-2026-0370, 0371 and 0372 (zvariant, zvariant_derive and zbus_names are unmaintained since zbus 6 took them in, published 17 Oct 2026). They come in through zbus 5, which Slint 1.18's winit backend and AccessKit still use; revisit on the next Slint upgrade.
- The plan: the plugin system moves forward to M2, before the editor (Mateus, 18 Oct 2026). The core keeps reading, editing, writing, showing and the player's controls; every file format (one plugin each), sound, export, tool and platform-specific feature becomes a plugin. Design in `docs/design/plugins.md`, decision record ADR 0008 (accepted with Mateus's answers: native plugins, XDG folders on Linux, two Linux builds (Wayland, deprecated X11), packages `oxiguitar` and `oxiguitar-plugins-basic`, Debian main as the goal, instrument classes for output plugins, v1.0 = viewer, editor, player and plugins); ROADMAP.md and ARCHITECTURE.md renumbered and redrawn (M2 plugins and window shell, M3 editor, M4 player = v1.0, M5 Guitar Pro 8 parity, M6 format plugins, M7 NAM, M8 RSE, M9 drums and hardware, M10 mobile).
- The mouse wheel over the page zooms the score, keeping the point under the pointer in place; Shift + wheel scrolls. Ctrl + wheel still zooms the whole interface, anywhere in the window.
- The background around the page is always dark (`#242528`), with or without Dark Page.
- Messages (errors, tool reports, exports) go to the footer instead of the status pill over the score, and stay until a newer one arrives.
- The app no longer builds Slint's system-tray support (ksni), which it never used; `deny.toml` no longer needs the Unlicense.

### Fixed

- The third-party licence file shipped in every package (`THIRD-PARTY-LICENSES.html`) was made from the desktop app's crates alone, so it missed the crates only `oxiguitar-cli` and the plugins use (`zip`, `quick-xml` 0.42, `zlib-rs`, `typed-path`, `nix`). It now covers the whole workspace, which is exactly what the packages are built from, and carries the crates' NOTICE files, as the Apache License asks (today `subsetter`'s).
- The speed-budget tests shared one temporary folder, and whichever finished first deleted it under the other: an occasional failure unrelated to speed. Each test now has its own folder.
- Release builds: the draft-release job unpacked the Windows .zip packages into folders and failed on them (v0.1.0's first tag build). It now keeps every package as it was uploaded, checks that there are nine package files and that each zip holds oxiguitar.exe, and makes the checksums on every build, so a build by hand tests it too; only a tag creates the draft release.

## [0.1.0] - 2026-10-17

Milestone M1 (the viewer) is complete. This is OxiGuitar's first tagged release: open a Guitar Pro 3–8 file and view it in standard notation, tablature, or both.

### Added

- Neighbouring dynamics keep apart: like chord names, each marking stays under its beat and the music opens up so it ends before the next one (ppp and pp on quarter notes touched).
- Release packages (`.github/workflows/release.yml`, scripts in `scripts/package/`): a portable .exe in a zip for Windows, an AppImage, a .deb and an .rpm for Linux, each for x86_64 and ARM64, and a universal .dmg for macOS, none code-signed. A v* tag builds them into a draft release with SHA256SUMS; started by hand, they stay under the run for 14 days. Each package is installed and started in CI: the .deb on Debian sid, the .rpm on Fedora, the AppImage on Ubuntu. The .deb, .rpm and .dmg register the Guitar Pro file types OxiGuitar opens (.gp, .gpx, .gp5, .gp4, .gp3; UI-4) with the placeholder icon as the file icon; the .exe carries the icon and its name and version for Explorer and Task Manager. Every package includes THIRD-PARTY-LICENSES.html, generated from `Cargo.lock` with cargo-about.
- Directions are engraved on their own line above the top staff: segno and coda signs (and their doubles) at the start of their bar; Fine, D.C., D.S. and their "al Coda", "al Double Coda" and "al Fine" forms, and "To Coda" with its sign, ending at the end of their bar.
- The user manual, published on GitHub Pages (https://mateusrdp.github.io/oxiguitar/, source in `docs/manual/`, built with mdBook by the "Manual" workflow): installing, opening files, the four layouts, tracks and notation buttons, score and interface zoom, dark page and dynamics, Infer Key Signatures, PDF export, keyboard and mouse. On macOS, interface zoom now uses ⌘ like the menus' shortcuts.
- Release packages (`.github/workflows/release.yml`, scripts in `scripts/package/`): a portable .exe in a zip for Windows, an AppImage, a .deb and an .rpm for Linux, each for x86_64 and ARM64, and a universal .dmg for macOS, none code-signed. A v* tag builds them into a draft release with SHA256SUMS; started by hand, they stay under the run for 14 days, each downloadable as the package file itself rather than a zip. Each package is installed and started in CI: the .deb on Debian sid, the .rpm on Fedora, the AppImage on Ubuntu. The .deb, .rpm and .dmg register the Guitar Pro file types OxiGuitar opens (.gp, .gpx, .gp5, .gp4, .gp3; UI-4) with the placeholder icon as the file icon; the .exe carries the icon and its name and version for Explorer and Task Manager. Every package includes THIRD-PARTY-LICENSES.html, generated from `Cargo.lock` with cargo-about.
- `scripts/install-desktop-entry.sh` also registers the Guitar Pro file types, and takes an AppImage as the program.
- The speed budget (M1): a 300-bar, 8-track file opens in under a second, from reading the file to the first tiles. A test opens a generated score as dense and as long as a real Guitar Pro 7 file the way the window does (0.18 s, or 0.23 s with all eight tracks shown), and CI's "Speed budget" job holds release builds to it. See `docs/testing.md`.
- `oxiguitar-testgen`: test scores written in a short text notation and saved as Guitar Pro 7 files, starting with the speed budget's eight-track band song. Test code only.
- Fuzzing of every file reader (M1): cargo-fuzz targets for Guitar Pro 3–5, Guitar Pro 6, Guitar Pro 7 and 8, the GPIF XML, and any file through format detection (`fuzz/`), seeded from the public fixtures. The "Fuzz" workflow runs each for four minutes on pull requests that touch a reader, and for six hours per reader when started by hand. M1's target is six hours per reader without a crash (lowered from 24); the first run met it on 16 October 2026, with no crash, hang or out-of-memory input in any reader.
- Visual regression tests (M1): fifty generated reference scores, kept in `fixtures/reference/` as Guitar Pro 7 files with the pictures they engrave to, read back through the reader, engraved and compared with a tolerance on every CI target. Failures leave the drawn picture and a picture of the differences, uploaded by CI. `OXIGUITAR_BLESS=1` writes new pictures after an intended change. See `docs/testing.md`.
- `oxiguitar-formats` reads Guitar Pro 6 (.gpx) and Guitar Pro 7 and 8 (.gp) files: the BCFZ/BCFS and ZIP containers and the GPIF score inside, with an import log of anything not carried over yet. Which notation each track shows (standard, tablature) comes from the file. All 15 GPX and GP files in the test corpus open; alphaTab reads the same notes from every one of them, bar for bar.
- Guitar Pro 6 tied notes with a stale fret take the fret of the note they continue; flat "bends" that Guitar Pro 7 writes on tied notes are dropped.
- Public test songs in Guitar Pro 6 and 7 format (`fixtures/gp/oxiguitar-test-song.gpx` and `.gp`), checked against the Guitar Pro 5 reader on the same music.
- Corpus tests (`cargo test --release -p oxiguitar-formats --test corpus`) that read every GPX and GP file and compare six songs saved in two formats; they run only where `corpus/files/` holds the private corpus.
- `docs/formats/guitar-pro-6-8.md`: what we learned about the containers and GPIF.
- Section markers keep their rehearsal letter (Guitar Pro 7 and 8); `oxiguitar-cli info` shows it as `[A] "Intro"`.
- `oxiguitar-layout`, the engraver: turns a score into one display list per page in the Page layout (VIEW-3). Standard notation and tablature share columns bar by bar (VIEW-1), and several tracks line up in one score (VIEW-4). It draws clefs, key and time signatures with key changes and cancelling naturals, notes, chords, rests, accidentals that follow the key within a bar, ledger lines, stems and beams by voice, flags, dots, ties, tuplets, repeats, volta brackets, double and final bar lines, sections, tempo, chord names, beat text, bar numbers, and the score header with credits and tuning (VIEW-6). Tablature-only tracks show their rhythm around the tab (VIEW-2), and drum tracks use a drum staff with the General MIDI kit. Spacing follows duration and widens where symbols would touch; systems are stretched to the line, an overfull bar is squeezed, and a system taller than the page is engraved with a smaller staff (NOT-1, NOT-2, NOT-4).
- `oxiguitar-cli render <file> --png PREFIX --pdf FILE`: engraves a score into PNG pages and a PDF, light or dark (`--dark`), with a choice of tracks (`--tracks 1,3` or `all`).
- Engraving tests: public fixtures, damaged scores, a 300-bar 8-track score (engraved in well under half a second), and every Guitar Pro file of the private corpus with all its tracks, checking that everything lands on the page and every glyph exists in the fonts (`cargo test --release -p oxiguitar-layout --test engrave`).
- `docs/design/engraving.md`: how the engraver works, and what it does not draw yet.
- CI shows failing tests as an annotation on the pull request.
- Effects and marks in the engraving (TAB-1, NOT-3):
  - **Between notes:** hammer-ons and pull-offs (arcs with H/P), slides between notes and into or out of them, bends and releases with their amounts.
  - **Along the music:** vibrato, trills, palm mute, let ring, harmonic kinds, tap/slap/pop, w/bar, fade in, pick strokes.
  - **On notes:** natural harmonics (diamond heads, `<12>` on tab), ghost notes in parentheses, accents and staccato, tremolo strokes, strums.
  - **Grace notes** before their main note.
  - **Dynamics** where the marking changes.
  - **Lyrics** under the staff, with room made for each syllable.

  Marks that run along the music get lanes of their own above the tablature, so they never collide.
- Chord diagrams of the chords used, in the score header (VIEW-6).
- `oxiguitar-tools` and the Tools menu's first tool, **Infer Key Signatures**: for scores that leave every bar in C major, as most tabs do, it sets key signatures from the notes, with key changes where the music modulates, and leaves chromatic music in C. It runs only when the user asks; the engraver shows what the file says. Every tool has the same small shape, so plugins can add tools in M5. `oxiguitar-cli tools` lists the tools and `render --tool ID` applies one.
- `--no-dynamics` hides dynamics markings (`Options::dynamics` in `oxiguitar-layout`).
- Characters the text font lacks, such as ♯ and ♭ in chord names, come from the music font.
- Tuplets that do not take the usual time are marked with their ratio, such as 5:3; the usual ones keep their single number.
- Tempo marks are shown only where the tempo changes, and never on top of each other.
- In the score header, the tuning goes under the credits when the two would meet.
- Track names at the start of each system when several tracks are shown: full names on the first system, short names after, as in Guitar Pro's multitrack view.
- The other three staff layouts (VIEW-3), checked against the Guitar Pro 8 user guide: **Vertical** (lines fill the window's width, one long sheet), **Horizontal** (every bar on one line) and **Parchment** (page-width lines with no page breaks, Guitar Pro 8's Page – Scroll). `oxiguitar-cli render --layout NAME [--width PT]`; long sheets are cut into PNGs of at most 8192 pixels.
- Letter paper beside A4 (`--paper letter`). PDFs are always in pages, whatever the layout.
- **The desktop app**, `oxiguitar` (crate `oxiguitar-app`, Slint), the first version of the viewer. File → Open (or `oxiguitar FILE`) opens any Guitar Pro 3–8 file; the score is drawn in tiles on a worker thread, so the window never waits. View → Layout (Page, Vertical, Horizontal, Parchment), Dark Page and Dynamics; the track list (F8) shows any set of tracks; the score-zoom slider (25–400 %) and interface zoom (Ctrl + wheel, Ctrl + + / − / 0); the Tools menu with Infer Key Signatures, greyed out with its reason when it cannot run; File → Export PDF… of the shown tracks on A4 or Letter (EXP-1); errors and tool reports in a status line. The system's own file dialogs (XDG desktop portal on Linux).
- Test builds of the app for every system, beside the command-line tool.
- Guitar Pro 3–5 tracks get the clef Guitar Pro gives them: bass clef for basses, treble at sounding pitch for keyboards and voices, treble 8vb for guitars (these formats store no clef).
- Keyboard tracks (pianos, organs, …) are shown on a grand staff with a brace: right hand in the treble clef, left in the bass clef, split by hand range.
- Tablature is shown by default only for fretted instruments. Each track in the list has two notation buttons, a G clef and TAB, drawn by our renderer and lit when on: standard notation, tablature, both, or neither (which hides the track, in step with its tick). `render --notation 2=tab,3=both` does the same.
- Tools → Infer Key Signatures is always offered: on a score that already has keys it replaces them if the notes say otherwise, and says so when they already fit.
- The app's icon: the placeholder pick (now with a rounded tip, darker green and a light sheen) as the window icon, a desktop entry with the app id `io.github.mateusrdp.OxiGuitar` for Wayland, and `scripts/install-desktop-entry.sh` for builds from source.
- A new track's default instrument is a steel-string guitar (General MIDI 25) rather than a piano.
- Cargo workspace, licence, contributor guide, credits, roadmap and architecture notes.
- CI on Windows, macOS and Linux (x86_64 and ARM64): formatting, lint, tests, minimum Rust version, licence and advisory checks, sign-off check and a no-network test.
- Test builds of `oxiguitar-cli` for every target on each push to `develop`.
- Placeholder app icon.
- Score model, first version (`oxiguitar-model`): score, master bars, tracks, staves, voices, beats, notes and the core effects, with exact fractional durations.
- `oxiguitar-formats`: recognises Guitar Pro 1–8, MuseScore, MusicXML, ABC and MIDI files from their contents, never their extension (FMT-6), and reads Guitar Pro 3, 4 and 5 files into the score model with an import log of anything it cannot carry over (FMT-2). Damaged files give an error with the byte position, never a crash (FMT-1).
- `oxiguitar-cli info`, `detect` and `manifest` commands.
- Public test songs in Guitar Pro 3, 4 and 5 format (`fixtures/gp/`) and a manifest of the private test corpus (`corpus/MANIFEST.toml`).
- Decision record 0003: OxiGuitar writes its own file readers.
- `oxiguitar-display`: the display list that layout produces and every renderer draws, with colour roles for light and dark pages, the bundled Bravura and Noto Sans fonts, and a reader for SMuFL metadata.
- `oxiguitar-render`: draws a display list into pixels (screen, PNG) and into PDF with embedded font subsets.
- `oxiguitar-cli specimen`: a test page of notation and tablature as PNG and PDF.
- Decision record 0005: the renderer draws one display list on the CPU for the screen and with krilla for PDF.
- GUI-toolkit spike in Slint, iced and egui (`spikes/gui/`), built on every target by an advisory CI workflow. Decision record 0004 chooses Slint.
- Licences of the crates planned for later milestones checked and recorded in CREDITS.md and ROADMAP.md.
- Interface design rules (`docs/design/ui.md`) from the first review of the GUI spike. The Slint spike follows them: menus only on top, collapsible palette groups, palette icons centred on their ink, interface zoom with Ctrl + wheel and Ctrl + + / − / 0, a score-zoom slider and a dark page. View → Layout lists the four staff layouts to come in M1: Page, Vertical, Horizontal and Parchment.
- Drop a file on the window to open it, on Windows, macOS and X11. Of several files dropped at once, the first opens. Not on Wayland yet: winit and Slint report no drops there (ADR 0006).

### Fixed

- Escape closes the Help notes (Keyboard and Mouse, About), as a click already did.
- View → Layout and File → Paper Size tick only the current choice.
- The score no longer blinks blank after a zoom, a new engraving (layout, tracks, paper, dynamics) or Dark Page: the old tiles, scaled to the new zoom, stay under the new ones until those cover the view.

### Changed

- The track list has no show tick any more: a track's notation buttons show and hide it (both off hides it, either button shows it again), which saves room and leaves one control per job.
- No View → Multitrack menu item either: showing a track's own buttons already shows it alongside the others, so the menu item did nothing the buttons didn't, for one more control to keep in sync.
- With Dark Page, the canvas behind the page is a touch darker, so it reads as its own grey rather than matching the menus and track list, while staying lighter than those.
- Guitar Pro 6–8 files open about twice as fast: the XML tree keeps every element in one list and borrows names and text from the file instead of copying them (`oxiguitar-cli info` on Seek and Destroy: 0.11 s instead of 0.26 s). The scores and import logs read from every GPX and GP file in the corpus are unchanged.
- Guitar Pro 6–8 beats keep their dynamic as a marking (`BeatEffects::dynamic`) as well as giving it to their notes as velocity, so the engraver can tell a marking from a velocity.
- Beat text at the end of a system no longer runs off the page; the page test now checks where each text ends, not only where it starts.
- Plan (Mateus, 16 Oct 2026): the core reads and writes Guitar Pro formats only. MuseScore, MusicXML, ABC and MIDI files, and tab derivation for staves without tablature, become plugins after the plugin system (M5). M1's "98 % of the corpus opens" counts Guitar Pro files only. Visual regression uses 50 generated reference scores kept in the repository. ROADMAP and README follow. Opening one of those files now says that a format plugin will open it, instead of "not supported yet".
- Voice 1's stems point up even when it is the only voice in the bar (Mateus, 16 Oct 2026). Stems on the staff now always follow the voice number.
- Stems follow the voice number, as Mateus asked after the first review: voices 1 and 3 up, voices 2 and 4 down, whenever a voice other than the first has notes in the bar (before, the first voice with notes went up and all others down, so voice 3 pointed down and a lone voice 2 pointed up). Drums always follow it; voice 1 alone still points its stems by where its notes sit. Rests of several voices move up or down by the same rule.
- Rhythm on tablature (tab-only tracks) shows every voice with the same rule: voices 1 and 3 with stems up above the tab, voices 2 and 4 with stems down below it. Before, only voice 1 was drawn, with stems down. Rests on tab move out of the staff into each voice's rhythm area, so they no longer cover fret numbers.
- Chord names stay over their beat. Instead of pushing a name sideways when it would touch the next one, the music opens up to make room. On tab-only tracks the chord names sit above the upward stems.
- Drum notes from Guitar Pro 3–5 files are kept as pitches (the General MIDI drum) rather than as string and fret, as the score model intends for instruments without strings.
