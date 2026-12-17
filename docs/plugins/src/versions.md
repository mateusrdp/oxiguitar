# Interface versions

The plugin interface has a major and a minor version, `MAJOR.MINOR`. A plugin's manifest says which it was built for (`"interface": "3.3"`), and the SDK it was built with knows that version.

**Interface 3 is the current major version**, and it has one version of everything: one score, one reader and one writer trait, one of each message. Nothing in it exists only so that older plugins keep working. A plugin built for interface 1 or 2 doesn't load in an OxiGuitar with interface 3 (Tools → Plugins says it needs updating): rebuild it with the newest SDK and ask for `"interface": "3.3"`. The entry point is `oxiguitar_plugin_v3`.

## How it grows

- **Every message has a number, its place in its enum.** New messages, contributions and manifest keys are added at the end, so the numbers of those before them never change. Tests in the interface crate pin every number and every encoding.
- **A plugin answers only what it knows.** It decodes each request and handles what it asks; a request it doesn't know fails to decode, and it answers that it can't read it (`Status::MALFORMED`). OxiGuitar then says the plugin doesn't know the request, so it may be built for an older interface, and carries on.
- **OxiGuitar loads plugins of its own major version** whose minor version is the same as its own or lower, and refuses a plugin that asks for a newer minor version, saying so in Tools → Plugins.
- **Changing what exists is a new major version**: a field added to a message or to the score, a field's meaning, a C table's layout. Every plugin is then rebuilt; the C tables must have exactly the size the interface gives them.

The score crosses the interface as its own types (`oxiguitar_plugin::score`), which mirror OxiGuitar's model: every mark the editor knows is a plain field where it belongs (free time and fermatas on a master bar, slurs, hairpins and beaming on a beat, spellings on a note), and what plugins keep is in the `plugins` maps of the score, its bars, tracks, beats and notes. A format plugin's writer gets the score without those maps: they are saved beside the score.

## History

| Version | Since | What it was |
| --- | --- | --- |
| 1.0 to 1.16 | OxiGuitar 0.2 to 0.23 | Grew by minor versions: a second score with extension lists, a second form of the selection, of tools with options and of footer messages with links, and plugin UI OxiGuitar drew from widget rows, each kept beside what it replaced |
| 2.0 | OxiGuitar 0.24 | 1.16 without the UI OxiGuitar drew: a plugin's UI is its own `.slint` file ([Your own UI in Slint](ui.md)) |
| 3.0 | OxiGuitar 0.25 | One version of everything: the score version 2 became the only score, with plain fields; one `Read`, `Write`, `Tool` (with options), `Notify` (with a link), `Score` and `Selection`; an effect that follows the score is prepared with its beats in `PrepareEffect`; track sections are views of place `track`; `replaces` and the UI source in the library are gone ([ADR 0016](https://github.com/mateusrdp/oxiguitar/blob/develop/docs/adr/0016-interface-3.md)) |
| 3.1 | OxiGuitar 0.26 | How a note is struck: new bits of a note's `realtime::flags` for the stroke's direction, the right-hand finger (`flags::finger`, `flags::with_finger`), a restrike and a glide; the manifest's `performs_every_beat` |
| 3.2 | OxiGuitar 0.27 | Automation tools: a tool's `hidden`, for a tool other plugins and the command line run with options, in no menu, palette or toolbar; `HostRequest::TrackSettings` and `SetTrackSettingsOf` (`Host::track_settings`, `Host::set_track_settings_of`), a plugin's own settings of any track |
| 3.3 | OxiGuitar 0.29 | Manuals: the manifest's `manual`, where a plugin's manual is on the web; `HostRequest::Packages` (`Host::packages`), OxiGuitar and every plugin in use with their homepages and manuals, for the AI assistant (oxiguitar-ai#29) |

**Build for the newest interface, 3.3** (OxiGuitar 0.29 and later): depend on the SDK at the tag of the newest OxiGuitar release (`v0.29.3`) and ask for `"interface": "3.3"`, as the template does. The table says what each minor version added. New messages come at the ends of their lists ([How it grows](#how-it-grows)).

If your plugin needs something the interface doesn't have, [open an issue](https://github.com/mateusrdp/oxiguitar/issues/new) saying what.
