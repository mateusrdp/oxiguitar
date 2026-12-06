# The plugin file and its manifest

## The file

A plugin file, `NAME.oxp`, is an uncompressed tar archive (since OxiGuitar 0.23) holding, in this order:

1. `manifest.json`, your manifest;
2. your plugin crate built as a C dynamic library, as `plugin.so` (Linux), `plugin.dll` (Windows) or `plugin.dylib` (macOS);
3. your crate's `ui` and `assets` folders, if it has them: your `.slint` files, pictures, data.

The library also carries the manifest, in a section of its own (`oxg_manifest`; `oxgmanif` on Windows, whose section names hold eight characters), and the two must be the same. OxiGuitar reads the archive's first members and that section with a parser of library files, so it learns what the plugin adds without running any of its code or unpacking anything. Plugin files carry no signature: OxiGuitar checks that the file is whole (a truncated download is refused before it is loaded), that its library is for this system and processor, and that it asks for an interface version OxiGuitar has.

You never write the section yourself: you write `manifest.json` beside `Cargo.toml`, `export_plugin!` puts its bytes in the section when the library is built, and `build-oxp.sh` packs the same file first ([Building for every system](building.md)). A plugin file made before OxiGuitar 0.23, the library alone renamed, is refused, saying it is of the old format.

## Your own files

The first time your plugin is loaded, OxiGuitar unpacks its file into the user's OxiGuitar folder (`unpacked/` in the data folder) and keeps it there, so later starts unpack nothing; it unpacks again only when the file changes. `host.own_files()` is that folder: `own_files()?.join("assets").join("model.bin")` is your `assets/model.bin`. Read from it, never write: it is replaced when your file is.

## manifest.json

The template's:

```json
{{#include ../template/manifest.json}}
```

| Key | Required | What it is |
| --- | --- | --- |
| `interface` | yes | The interface version the plugin was built for, `"MAJOR.MINOR"`: `"2.0"` ([Interface versions](versions.md)) |
| `id` | yes | Unique among all plugins: 1 to 64 lowercase letters and digits, in parts joined by single `.` or `-`. Start it with your own name (`jane.chord-finder`); ids starting `oxiguitar.` are ours. Never change it once released: settings and the disabled list refer to it |
| `name` | yes | What users see, in the plugin manager and in footer messages |
| `version` | yes | `MAJOR.MINOR.PATCH`, optionally `-PRERELEASE` (`1.2.0-beta.1`), equal to the crate's version. Of two files with the same `id`, the higher version is used |
| `description` | no | One or two sentences for the plugin manager |
| `authors` | no | A list of names |
| `license` | no | An SPDX expression, such as `"MIT OR Apache-2.0"` |
| `homepage` | no | Where the plugin comes from, and where its users report problems |
| `manual` | no | Where its manual is on the web, an `https:` address: the page users and the AI assistant read to learn how to use it. A plugin without one is a plugin the assistant can't explain (interface 3.3) |
| `conditions` | no | Where it can run (below); it is never loaded elsewhere |
| `requires` | no | The service interfaces it calls through the host ([Services](services.md)) |
| `formats` | no | The file formats it reads or writes ([Formats](formats.md)) |
| `services` | no | The services it implements ([Services](services.md)) |
| `instruments` | no | The instruments it offers the player ([Instruments](instruments.md)) |
| `effects` | no | The effects it offers a track, after its instrument ([Instruments](instruments.md)) |
| `events` | no | The kinds of event it wants: `"score"`, `"selection"`, `"playback"` ([Events](events.md)) |
| `draws` | no | It draws on the page where it keeps data ([Drawing on the page](drawing.md)) |
| `performs` | no | It plays each track's notes its own way ([Playing the notes your own way](playing.md)) |
| `performs_every_beat` | no | With `performs`: it is given every beat of a track, not only the marked ones, to read the rhythm (interface 3.1) |
| `tools` | no | Its entries in the Tools menu, and in any menu and on the palette. A tool's `options`, a JSON Schema, lets other plugins run it as told, and `hidden` keeps an automation tool out of every menu (interface 3.2) ([Tools](tools.md)) |
| `folders` | no | The folders it shares with the user, by name, beside `plugins` in OxiGuitar's folders; OxiGuitar creates the user's at start, and the plugin asks where each is by its name ([Settings](settings.md#shared-folders)) |
| `exporters` | no | Its formats in File → Export Audio… ([Exporters](exporters.md)) |
| `needs` | no | The plugins it can't work without, each `{"id": …, "version": …}` with the lowest version that will do |
| `views` | no | Its own UI in Slint: windows, panels, track sections and export options ([Your own UI in Slint](ui.md)) |
| `ui` | no | The `.slint` file its views' components are in, a path inside the plugin file such as `"ui/main.slint"`: in the crate's `ui` or `assets` folder ([Your own UI in Slint](ui.md)) |

**Unknown keys are refused when you build and ignored when OxiGuitar reads.** The test `export_plugin!` adds fails on a key the SDK doesn't know, so a typing mistake (`"servces"`) shows up in `cargo test`. An older OxiGuitar reading a newer plugin's manifest skips keys it doesn't know, so new keys never stop a plugin from loading.

A manifest is at most 1 MiB. Real ones are a few hundred bytes.

## Plugins that need other plugins

A plugin that is no use without another one lists it under `needs`: an amp plugin that processes what an instrument plugin plays, say.

```json
"needs": [{ "id": "oxiguitar.midi", "version": "1.0.0" }]
```

When a need isn't met (the plugin is missing, older than the version given, disabled, or can't be used here), OxiGuitar doesn't use yours: the footer says so as an error, and Tools → Plugins says why. For a service you can do without, list its interface under `requires` instead and handle the error when no plugin implements it ([Services](services.md)).

## Conditions

```json
"conditions": { "os": ["linux"], "arch": ["x86_64", "aarch64"], "display": ["wayland"] }
```

Every list given must hold the running system's value; an empty or missing list allows any.

| Key | Values |
| --- | --- |
| `os` | `linux`, `macos`, `windows` (later `android`, `ios`) |
| `arch` | `x86_64`, `aarch64` |
| `display` | `wayland`, `x11`, `windows`, `macos`: the display system OxiGuitar was built for. On Linux there are two builds of OxiGuitar, Wayland (the default) and X11 |
| `cpu` | Processor features the code needs, all of them, as Rust names them: `avx2`, `fma`, `avx512f`… on x86-64, `neon`, `dotprod`, `sve`… on ARM64. |

A plugin whose conditions don't hold is listed in Tools → Plugins with the reason, and never loaded. A plugin file is already built for one system and processor, so you need `os` and `arch` only for a file that would load but can't work (a universal macOS file that works on Apple Silicon only, say). `display` matters for plugins that talk to the windowing system. Services have conditions of their own, beside the plugin's.

**Choose when building, not by looking around.** A plugin may look at the environment while it runs (an environment variable naming the session, say) and pick what to do from it, or carry code that never runs on the system it was built for. It shouldn't. OxiGuitar doesn't check for it, but its own code and official plugins never do it: what differs between systems is chosen when building (Cargo features, `cfg`, one file for each system), and the conditions above keep each file to where it works. Code that is meant to run everywhere but that a library's bug stops somewhere is fine.

`cpu` lets you ship a faster build beside a plain one. Build the plugin twice, with the same id and version: once plainly, and once with `-C target-cpu=x86-64-v3` and `"cpu": ["avx2", "fma"]` in its manifest. On a processor without those features that file can't be used and the plain one is; where both can be used, the one needing more features is. A feature name OxiGuitar doesn't know counts as missing, so a build is never loaded on a guess.

## Rules the checks enforce

OxiGuitar refuses a manifest that breaks these, and Tools → Plugins names the first problem; `cargo test` (through `export_plugin!`) names them all:

- the ids are valid and unique: the plugin's; each format's; each instrument's; each view's; each service's within its interface;
- names and views' titles aren't empty;
- a format reads or writes, and one that reads has at least one signature;
- extensions are lowercase and without the dot (`"gp5"`, not `".GP5"`);
- a folder of the plugin's own name has 1 to 24 lowercase letters, digits and single hyphens, and isn't `plugins`, `data` or `cache`;
- a palette button has a symbol or a text of at most 5 characters;
- a track section's view has a track section of the same id, and an export's `options` name a view whose place is `export`.

`cargo test` also checks what only the code can tell:

- the manifest asks for an interface this SDK has (2.0 or an earlier 2.x), and its version is the crate's;
- it has no key the SDK doesn't know (a plugin of interface 1 that still declares `tabs` is told so);
- every format, service, tool and view declared is implemented, and every track section has its view.
