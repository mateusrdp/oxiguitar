# 0016 — Interface 3.0: one version of everything

- Status: accepted (Mateus, 29 Nov 2026)
- Date: 2026-11-29
- Milestone: v1.0
- Goes on from: ADR 0015 (interface 2.0), ADR 0008 (plugin architecture)

## Context

Interface 2.0 (ADR 0015) removed the UI the core drew for plugins, but kept everything else interface 1 had grown, including the older forms that later minor versions had added alongside: the score version 1 and version 2 with its extension lists, `Request::Tool` and `Tool2`, `Notify` and `Notify2`, `Read`/`Write` and `Read2`/`Write2`, two forms of the selection event, `PrepareEffect` and `PrepareFollowing`, the UI source handed over by the library and by a file, track sections declared apart from their views, `replaces` with its carry-over of settings and files, and the host's checks of a plugin's minor version.

On 29 Nov 2026 Mateus asked for one source of truth for the interface everywhere, stable before v1.0, even if plugins have to be rewritten: "No compatibility versions and layers." On how it grows from here: "New messages should be appended, which means the previous messages' numbers should be preserved anyway. Don't worry about compatibility. The plugin interface should just check what's being asked of it. If it doesn't exist, it says so and rejects the message." On `replaces`: "Drop it".

## Decision

- **Interface 3.0 has one version of each thing.** The score version 2 becomes the only score (`score`), with plain fields where version 2 had extension lists. There is one `Read`, one `Write`, one `Answer::Read`; `Request::Tool { tool, options }`; `HostRequest::Notify { level, text, link }`; one `Score` request answered with its revision; one `Event::Selection`, the editor's; `PrepareEffect { .., beats }`, and `PlayedBeat.content` is the whole beat. `Request::Ui` and `Answer::Ui` go: a plugin's UI is the manifest's `ui` file, required when it has views. A track section is a view of place `track`, with `plays` and `does_not_play`. `replaces` goes, and with it the carry-over of settings, data folders and track settings.
- **A message's number is its place in its enum.** New messages, contributions and manifest keys are appended, and the numbers before them never change; `message_numbers_are_frozen` pins every one. A plugin that gets a request it doesn't know fails to decode it and answers `Status::MALFORMED`; the host says the plugin doesn't know the request, so it may be built for an older interface.
- **Nothing filters by minor version.** The host loads plugins of its own major version with a minor version up to its own, and sends them everything; `Since`, `knows_minor` and the extension filters are gone. The C tables must have exactly the size the interface gives them.
- **Any change to what exists is a new major version**: a field added to a message or to the score, a changed meaning, a table's layout.
- The entry symbol is `oxiguitar_plugin_v3`; the manifest asks for `"3.0"`; the SDK crates are at 3.0.0.

## Consequences

- Every plugin is rebuilt with the 3.0 SDK and released again. The Guitar Pro 3, 4 and 5 readers, which used version 1, now hand the host everything they read. Plugins that used `Tool2`, `Notify2`, `score2` or `prepare_following` move to the single forms; manifests move their track sections into views and drop `replaces`.
- A plugin built for interface 2 doesn't load in OxiGuitar 0.25 and later, and Tools → Plugins says it needs updating. A leftover `soundfont.oxp` or `wav.oxp` was built for interface 1 and isn't loaded either.
- A `.oxg` file that interface 2's OxiGuitar wrote keeps what plugins kept in the score in version 2's shape: 3.0 says another version wrote it and opens the score file without it.
- A field added to the score after v1.0 is a new major version, and every plugin is rebuilt. That is the price of having one score; the alternative, extension lists, is what this decision removes.
- The core's tests that load released plugins take the latest release built for interface 3, so releases (or pre-releases) of the Guitar Pro, MIDI and export plugins built for 3.0 come before the core's.
