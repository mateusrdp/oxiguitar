# Tools and changes to the score

A plugin can add menu entries and change the open score. Every change goes through the core, as one step the user can undo and redo: a plugin never changes the score behind the editor's back.

## Tools

List each tool under `tools` in the manifest, with an `id`, the menu entry's `name` in title case, and a one-sentence `description` (`oxiguitar-cli tools` shows it):

```json
"tools": [
  { "id": "octave-up", "name": "Up an Octave", "description": "Moves every note of the score up an octave." }
]
```

Your `Plugin` hands out each one from `tool(id)`, as something implementing `Tool`. When the user picks the entry, the core calls its `run`, on a thread of the core's: return a sentence about what it did ("Moved 312 notes up an octave."), which the footer shows with your tool's name, or an empty one to say nothing, or an error saying why it couldn't run. A tool runs with no score open too (the contract suite tries it), so check.

## On the palette and in other menus

A tool says where else it shows, and a contributor's tool needs no change to OxiGuitar to be on the palette:

```json
"tools": [
  { "id": "open", "name": "Open Wah-Wah", "description": "Puts an open wah-wah mark on the caret's beat.",
    "palette": { "section": "Effects", "symbol": "U+E5E7" } },
  { "id": "count", "name": "Count the Notes", "description": "Says how many notes the selection holds.",
    "menu": "page" }
]
```

| Key | What it is |
| --- | --- |
| `palette` | A button on the palette: `section` is one of the palette's own sections (`"Effects"`), a new one of yours, at most 24 characters, which comes after the core's, or absent for the **Plugins** section, which all plugins share; the button shows `symbol`, a glyph of the music font by its SMuFL code point (`"U+E5E7"`), or `text`, at most 5 characters. One of the two. The tool's `name` is the button's tooltip, and the palette's search finds it |
| `menu` | The menu its entry goes in: `file`, `edit`, `view`, `tools` or `help`; `page`, the right-click menu of the page; `track`, the right-click menu of a track's row; or any other name, at most 24 characters, for a menu of your own on the menu bar, between Tools and Help. Plugins that name the same menu share it |
| `edits` | `false` for a tool that doesn't change the score, such as one opening your settings ([Settings](settings.md#a-settings-window)): its menu entry works with no score open, and it runs while the song plays. Absent or `true`, the tool is an edit: its entry is greyed out until a score is open, and OxiGuitar refuses it while the song plays |
| `shortcut` | The keys that run it, as `"Ctrl+Shift+W"`: Ctrl, Alt or both, Shift if wanted, and one letter, digit or punctuation mark. A shortcut needs Ctrl or Alt, so it never takes a key that enters notes. OxiGuitar's own keys come first; between plugins, the first in plugin order keeps the keys and the footer names the others at start. Help → Keyboard Shortcuts lists them, and a palette button's tooltip names its keys |
| `toolbar` | A button in the toolbar's **Plugins** section, the one section all plugins' buttons share, after OxiGuitar's own: `symbol` or `text`, as for the palette. The button is small (an 18-pixel icon), so a symbol or one or two letters read best. For what users click often |
| `hidden` | `true` for an automation tool (interface 3.2): it runs only when another plugin or the command line runs it with options, so it is in no menu, palette or toolbar and has no keys, and it needs an `options` schema ([Automation](#automation-tools-with-options)) |

A palette tool is a button, not a mode: a click runs it, as a menu entry does. The same goes for a toolbar button. A tool with `palette` or `toolbar` and no `menu` is a button only; give it a `menu` too to have both. A tool with none of the three is in the **Plugins** menu, between Tools and Help, which all plugins share.

The rule is the same everywhere a plugin adds something (Mateus, 16 Nov 2026): name a place of OxiGuitar's own, name a new one of yours, or name none and land in Plugins. OxiGuitar puts nothing of its own in the Plugins menu or the palette's Plugins section, so what plugins add stays apart from the core's unless its author chose otherwise. A manifest whose palette section or menu name is too long, or whose button has neither or both of `symbol` and `text`, is refused.

## Running tools

A plugin can run any tool there is, the core's and other plugins', as the user would from its menu: to automate a procedure, or for a plugin that acts for the user (such as a chat with a language model).

- `host.tools()` lists them: `ToolEntry { owner, id, name, description, edits, options }`, the core's first (owner `CORE_TOOLS`, `"oxiguitar"`: its Tools menu, with Transpose, Find Fingering, Fit Bars and Harmonize, and its automation tools, below), then each plugin's (owner its id), hidden ones included. `options` is the JSON Schema of what runs the tool as told, as JSON text, or `None` for a tool that runs only as from its menu.
- `host.run_tool(owner, id, options)` runs one and returns its report once it has run. With `options` (a JSON object its schema describes) it runs as told, without asking the user: `{"amount": 2, "scope": "track"}` transposes the caret's track up a tone. Without, it runs as from its menu: a tool with a dialog opens it for the user. An edit runs only with a score open and not while the song plays, as one change the user can undo. Ask from a thread of your own, never from inside a tool's `run`: the core runs one tool at a time, and refuses that.
- `host.select(selection)` moves the caret or the selection first, as the user would: select bars, then run a tool on the selection.

To let other plugins run **your** tool as told, give its manifest entry an `options` schema: `Tool::run` then gets the options as a JSON value when another plugin runs it as told, and `None` when the user picked it. Check them: the host checks only that they are an object.

```json
"tools": [
  { "id": "octave-up", "name": "Up an Octave", "description": "Moves every note of the score up an octave.",
    "options": { "type": "object", "properties": { "octaves": { "type": "integer", "minimum": 1, "maximum": 3 } } } }
]
```

File's entries (open, save, export) are not tools: files stay the user's.

## Automation: tools with options

Automation is optional: nothing here runs on its own. It is how one plugin, the command line or a test drives a feature without a window, whoever asks (a script, a test, a chat with a language model). Each repository owns the tools for its own features: OxiGuitar's for the editor, yours for what your plugin adds.

**The core's automation tools** (owner `"oxiguitar"`) run the editor's own commands, so each does exactly what its button, menu entry or Inspector field does, as one change the user can undo:

| Tool | What it does |
| --- | --- |
| `palette` | Puts any palette item (note values, rest, dots, ties, triplet, repeats, dynamics, accidentals, every note and beat effect) on notes, beats or bars, or takes it off: `{"item": "palm-mute", "on": true, "where": {"track": "Rhythm", "strings": [6], "frets": [0]}}`. `on` sets rather than switches: places already so are left alone |
| `song` | The Song tab's fields: title, subtitle, artist, album, words, music, copyright, transcriber, instructions, notices |
| `track` | Add, duplicate, delete, move up or down; name, short name, program, drums, tuning, capo, frets, volume, pan, mute, solo, effect order, playing chord diagrams |
| `bar` | Insert, append, delete, clear; time and key signature, clef, tempo, triplet feel, repeats, alternate endings, directions, section, double bar, free time |
| `beat` | Insert, delete, clear, move, move to a voice; text, chord, tuplet, the whammy bar's curve |
| `note` | Add a fret on a string, a pitch or a drum; delete; change the fret, the fingers, the bend |

They work on the caret and the selection, or on the places their `where` option names: a `track` by number (from 1) or by name, `bars` and `beats` (from 1, one number or the first and last), a `voice`, and `strings`, `frets` or `pitches` to keep only matching notes. Their schemas, from `host.tools()` or `oxiguitar-cli tools`, say the rest; a mistake comes back as a sentence that says what to change.

`oxiguitar-cli run SONG.gp OUT.gp TOOL '{...}'` runs the same tools on a file.

**Your own automation tools**: give a tool an `options` schema, and `"hidden": true` when it has no menu entry of its own (setting a track's amp, say). What your Track-tab section keeps for a track, a tool reads and sets for any track with `host.track_settings(track)` and `host.set_track_settings_of(track, &settings)` (tracks from 0; one change the user can undo, allowed while the song plays, as the section's own change is). Check its options and answer a mistake with a sentence a caller can act on: an unknown key, a value out of range, a track that isn't there. Name places the way the core does: the SDK's `automation` module reads a track by number from 1, by name or as `"all"` (`automation::track`, `automation::tracks`), and a `where` option of track, bars, beats and voice, falling back on the selection (`automation::Where`), with their schemas (`track_schema`, `where_schema`) for your manifest.

```json
"tools": [
  { "id": "amp", "name": "Amp", "description": "Turns the amp on or off on a track and picks its model.", "hidden": true,
    "options": { "type": "object", "properties": { "track": { "type": ["integer", "string"] }, "on": { "type": "boolean" } } } }
]
```

## Changing the score

A tool, a view's button or anything else in your plugin changes the score the same way:

1. Ask for it: `host.score()` gives the score and its **revision**, a number that changes with every change to the score (score events carry it too). `None` when no score is open.
2. Change your copy.
3. Hand it back: `host.apply(revision, "Up an Octave", score)`. The name is what the Edit menu shows ("Undo Up an Octave"), a few words.

The core takes the whole score and records the difference as one change; the page shows it a moment later, and plugins that listen hear `Event::ScoreChanged`. `apply` answers once the change is made, so the score you ask for next is the changed one (inside a tool's `run` it answers at once: the change is made right after). If the score changed since your revision (the user typed a note while your tool worked), the core refuses the change with an error: ask for the score again and redo it, or tell the user. A score the core can't hold (a staff missing bars, a fraction with a zero denominator) is refused the same way.

## The selection

A plugin that lists `selection` under `events` hears `Event::Selection`, the selection as the editor has it:

- `Caret { track, staff, voice, bar, beat, string }`: nothing selected, the caret on a beat of a voice (beats count in their own voice) and on a string of the tablature (from 1, the highest; 0 on a staff without strings);
- `Beats { track, staff, voice, from, to }`: a run of beats of one voice;
- `Bars { first_track, last_track, first_bar, last_bar }`: whole bars across tracks;

and `None` when no score is open. Everything counts from 0 but the string.

A tool that only needs the selection when it runs asks for it instead: `host.selection()` answers with the same `Selection` as it is now, and the plugin needs no `selection` event. The events are for what follows the caret as it moves.

## Your own data, and marks on beats

A plugin can keep data of its own anywhere in the score: on the score itself, a bar (of every track), a track, one staff's bar, a beat or a note. Each of those has a `plugins` map, plugin id to a JSON object as text: one entry a plugin and place, under your id.

A beat can also carry a mark: an entry under your id in `beat.effects.marks`, a few characters (at most 16) that the engraver sets over the beat, with the playing techniques, in the text font.

Put them on your copy of the score and hand it back with `host.apply`; take them off the same way. They travel with their place when the user copies, cuts or moves it, and undo takes them back; a bar the user clears keeps its own data, and bars made anew (an inserted bar, re-barring) start with none. Every plugin reads every note's pitch, string, fret, value and marks from the same score; the data is only for what OxiGuitar has no field for. No score format holds them, so OxiGuitar saves them in the file it keeps beside the score (`song.gp.oxg`) and never sends them to a format plugin, nor names them as a loss. Leave other plugins' entries as they are. An effect of yours that follows the score gets each beat's with the beat ([Instruments](instruments.md#following-the-score)).

## Reading the engraved page

`host.engraving()` gives the open score as the window shows it now, in the layout and with the tracks the user chose; `None` when no score is open or in a program without a window:

- `revision`: the score's revision it was engraved from;
- `pages`: each page's `width` and `height` in points, and its drawing as a drawing's items ([Drawing on the page](drawing.md#items)): text in the text or the music font, lines, rectangles and paths, in the four colour roles;
- `beats`: where each beat is: its `track`, `staff`, `bar`, `voice` and `beat`, the `page` it is on, and its box on that page (`x`, `y`, `width`, `height`, in points; the box spans its staff's height).

Read it to place something of your own beside the music, to measure the page, or to find what is drawn where. To put something on the page itself, draw it ([Drawing on the page](drawing.md)), or for a few characters give a beat a mark (above).

## The score

`host.score()`, `Host::apply`, and the readers and writers ([Formats](formats.md)) use `oxiguitar_plugin::score`, which mirrors OxiGuitar's model: every mark the editor knows is a plain field where it belongs. Keep what you don't change as it is when you hand a score back.
