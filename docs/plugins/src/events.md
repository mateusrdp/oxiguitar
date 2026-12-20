# Events and the open score

A plugin that follows what the user does subscribes to events: OxiGuitar pushes each one to it as it happens. Nothing polls, and a plugin that wants nothing hears nothing.

## Subscribing

```json
"events": ["score"]
```

| Kind | Events | Sent today |
| --- | --- | --- |
| `score` | `ScoreOpened { revision }`, `ScoreChanged { revision }`, `ScoreClosed` | Yes |
| `selection` | `Selection(Some(selection))`, the caret, a run of beats or whole bars as the editor has them, or `Selection(None)` when no score is open ([Tools and changes](tools.md#the-selection)) | From the editor (OxiGuitar 0.5) |
| `playback` | `Playback(Playback { playing, at, seconds })`: playback started or stopped (a pause stops it); while it plays, the cursor reached another beat or jumped (a seek, a loop going round, even within one beat); while it doesn't, the place moved (the caret, where Play starts) | Yes |

Positions are a bar and a beat of a voice, both from 0; tracks are numbered from 0. A score's `revision` is a number that changes with every score opened or changed in the session. The window holds one score at a time, so a score that replaces another comes as `ScoreOpened`, with no `ScoreClosed` before it.

Playback events come only from playback heard live, a note's preview included. An audio export renders the song on its own and sends none, and the two never overlap: an export stops the song, and Play waits until it is done. So an instrument that only sounds live, such as one that sends MIDI to another program, plays while the last `Playback` it heard says `playing` and stays silent otherwise. Starting and stopping are never merged away in the queue, even for a plugin slow to answer (only positions within the same state are), and an export waits until every event sent before it has been delivered, so the plugin has heard Stop before the export's render begins. The Play event can still reach it a moment after the first notes are rendered: hold them briefly rather than drop them.

`seconds` is score time at 100 % speed, repeats unrolled. When playback starts, and when the user seeks while it plays, the event carries the time the sound was sent to, at once; the clock reaches it only after the sound already on its way to the speaker has played, and that lag is not reported as a move.

## Receiving

```rust,ignore
fn event(&self, event: &Event) { … }
```

`Plugin::event` is called on one thread of the host's, which delivers every plugin's events in order. **Keep it short**: note what happened, set the properties of a view that should show it (`host.set_view`), and return. While one plugin's `event` runs, the next plugin's events wait.

Events that say where something is now (the selection, the playback position, a score's revision) replace one of the same kind still waiting for your plugin, so a slow plugin gets the latest rather than a backlog. A plugin that panics on an event is withdrawn, like any plugin that fails ([What a plugin is](what.md)).

The template's panel:

```rust,ignore
{{#include ../template/src/statistics.rs:event}}
```

## The open score

Score events carry no score. A plugin that needs it asks:

```rust,ignore
let score: Option<oxiguitar_plugin::score::Score> = host.score()?;
```

`None` means no score is open. The core converts the score into the interface's types for each request, which takes milliseconds for a short song and tens of milliseconds for a long one, so ask once per revision, when you need it, rather than in every `event` or every `content`. The template asks the next time its tab is drawn, and only if a score event came since:

```rust,ignore
{{#include ../template/src/statistics.rs:score}}
```

The score you get is a copy: changing it changes nothing in OxiGuitar. Edits will go through the core as undoable commands, from the editor's release.
