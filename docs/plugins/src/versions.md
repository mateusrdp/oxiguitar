# Interface versions

The plugin interface has a major and a minor version, `MAJOR.MINOR`. A plugin's manifest says which it was built for (`"interface": "3.3"`), and the SDK it was built with knows that version.

**OxiGuitar 1.0, the first public release, has interface 3.3.** It is the baseline: everything this guide describes is in it, and later interfaces build on it. The entry point is `oxiguitar_plugin_v3`.

## How it grows

- **Every message has a number, its place in its enum.** New messages, contributions and manifest keys are added at the end, so the numbers of those before them never change. Tests in the interface crate pin every number and every encoding.
- **A plugin answers only what it knows.** It decodes each request and handles what it asks; a request it doesn't know fails to decode, and it answers that it can't read it (`Status::MALFORMED`). OxiGuitar then says the plugin doesn't know the request and carries on.
- **OxiGuitar loads plugins of its own major version** whose minor version is the same as its own or lower, and refuses a plugin that asks for a newer minor version, saying so in Tools → Plugins.
- **Changing what exists is a new major version**: a field added to a message or to the score, a field's meaning, a C table's layout. Every plugin is then rebuilt; the C tables must have exactly the size the interface gives them.

The score crosses the interface as its own types (`oxiguitar_plugin::score`), which mirror OxiGuitar's model: every mark the editor knows is a plain field where it belongs (free time and fermatas on a master bar, slurs, hairpins and beaming on a beat, spellings on a note), and what plugins keep is in the `plugins` maps of the score, its bars, tracks, beats and notes. A format plugin's writer gets the score without those maps: they are saved beside the score.

## Which version to ask for

Ask for `"interface": "3.3"` and depend on the SDK at the tag of the newest OxiGuitar release (`v1.0.0`), as the template does.

If your plugin needs something the interface doesn't have, [open an issue](https://github.com/mateusrdp/oxiguitar/issues/new) saying what.
