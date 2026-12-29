# Tracks and notation

The **Tracks** tab of the bottom panel shows every track of the song: its name, its mixer, its notation buttons and an overview of the track across the song. **View → Panels → Bottom** (F8) hides or shows the panel, a click on the open tab's name folds it away, and dragging its top edge makes it taller or shorter.

- **Click a name** to select that track: the caret moves to it ([Editing](editing.md)). Shift-click a shown track to hide it (at least one must remain); Shift-click a hidden track to add it. Ctrl-click does nothing. A track is shown while its clef or TAB button is on.
- **Click a hidden track's notation button** to show it with the others, lined up bar by bar in one score. There's no separate "show all" switch: showing each track you want is enough.
- With several tracks, each system starts with the tracks' names.
- **Right-click a name** for the track's menu: Properties…, Transpose…, Add Track, Duplicate, Merge Into…, Move Up, Move Down and Delete…. Delete asks first; Undo brings a deleted track back.

## Adding, moving and deleting tracks

**Add Track** (also Edit → Add Track) adds a steel-string guitar in standard tuning after the track, with empty bars, and moves the caret to it. **Duplicate** copies the track with its notes, named "… (copy)". **Move Up** and **Move Down** change its place in the song. The tracks you had on the page stay there wherever they move, and when the caret's track is deleted the caret goes to the nearest track still shown.

## Merging tracks

**Merge Into…** (in a track's right-click menu, and Edit → Track → Merge Track Into…) writes the track's notes into another track, then deletes it. Undo brings both back as they were.

- **Into**: the track that takes the notes. A drum track merges only into another drum track, and other tracks only into tracks that aren't drum kits.
- **Its voices**: which of the track's voices to take (those with notes start ticked). With one voice ticked, **Into voice** says which voice of the other track it goes into. With several, each goes into the voice of the same number.
- **Discard unisons**: leaves out a note when the other track plays the same pitch at the same moment.

Both tracks must have compatible ranges: every note merged must be one the other track can play, from its lowest open string to its highest fret. If not (a bass into a guitar, say), nothing is merged: **Incompatible tracks** shows, and the footer says how many notes are out of range and the other track's range. Transpose the track first (right-click its name → Transpose…), then merge.

Where the two rhythms differ, notes are cut where the other track's notes start or end, and the pieces are tied, so everything sounds as before. Notes keep their strings and frets where they can. Where the other track's tuning can't play a note on its string, or the string is taken, the note moves to a free string at the same pitch. If every string that could play some notes is taken at that moment, a question says how many before they are left out. In the rare bar whose two rhythms can't be written in one voice, nothing is merged and the footer names the bar. The other track keeps its name, sound, mixer and lyrics; its lyrics stay on their notes.

## Track properties

The **Track** tab on the right shows the caret's track (click a track's row to select it; a double-click on its row shows the tab too) and changes it as you use it, each change a step to undo:

- **Name**, and a short name for the systems after the first.
- **Instrument**: the General MIDI sound, or Drum Kit. Click it and type to narrow the list: "guitar" leaves only the guitars, "el bass" the electric basses. **Enter** picks the first one left.
- **Played by**: shown only when more than one installed instrument plugin can play the track, such as a SoundFont player and a plugin that sends the notes to another program. A track you never set plays on the first one listed. The choice is kept beside the score, in `FILE.oxg`; opened where that plugin isn't installed, the track plays on the first one and the footer says so, and the choice stays in the file for the computer that has it, even if you edit the track there.
- **Strings**: none for an instrument without tablature, or 3 to 10. **Capo** and the number of **frets**.
- **Play chords**: the track's chord diagrams (the chords shown over the music, Chord… or A) are played too, each until the next one, as a quick downstroke of the strings the diagram shows ([Playing a score](playback.md#playing-the-chords)).
- **Tuning**: its notes and name come first, then a key and a pattern. The patterns are Standard, Drop (the lowest string a tone down, as Drop D), Open with the root on the lowest string (Open D, Open E), Open with the fifth on the lowest string (Open G, Open A), and Other, where you type the notes of any tuning ([Your own tunings](#your-own-tunings)). Tunings are named the same way at the top of the page: "Standard tuning", "Tuning: Drop D", or the notes.
- **Chords**: the track whose chord names and diagrams show above this one. Every track is listed; picking this track itself shows none.
- **On change**: **Keep pitches** finds new frets near the old ones; **Keep frets** lets the notes change.

A tuning that can't be (a wrong note, or notes that don't match the strings) says why in red under Tuning and changes nothing. If the new strings or capo can't play some notes, a question says how many before they are left out. Plugins add their own sections under these; sections that change the sound after the instrument have arrows to put them in the order they work in ([Playing a score](playback.md#each-tracks-sound)).

### Your own tunings

Pick **Other** under Pattern, and two more rows show:

1. **Notes, lowest first**: the note of each open string, from the lowest: `B1 A2 E3 B3 E4 D5`. Write sharps as `#` and flats as `b`. The number is the octave (a guitar's lowest string is E2, its highest E4); a note without one goes above the note before it. Give one note per string: for another number of strings, pick Standard, change **Strings**, then pick Other again.
2. **Save as**: a name for the tuning. From then on it is in the Pattern list, after Other, for every track and every song. Picking it sets the track's strings too.

To rename a saved tuning, pick it and change its name. To change its notes, type the new ones and save them under the same name. To forget it, pick it and clear its name; tracks that use it keep their strings.

The names are kept in `settings.json` ([where it is](plugins.md)), not in the song, so the top of the page shows the notes, which anyone can read. You can also write them there yourself while OxiGuitar is closed:

```json
"tunings": {
  "Open C6": "C2 A2 C3 G3 C4 E4",
  "Portuguese": "B1 A2 E3 B3 E4 D5"
}
```

![The Track tab: the track's name, short name, instrument, strings, capo and frets, its tuning, and below them the sections its plugins add](images/track-tab.png)

## Notation buttons

Each track has two buttons at the end of its row: **TAB** for tablature and a **treble clef** for standard notation. A lit button is on. Tracks without strings have only the clef; drums have both, their tablature showing each drum's number ([Drums](editing.md#drums)).

| TAB | Clef | The track shows |
| --- | --- | --- |
| on | on | standard notation above tablature |
| off | on | standard notation |
| on | off | tablature, with the rhythm drawn around it |
| off | off | nothing: the track is hidden |

Clicking either button of a hidden track shows it again, with that notation. The last track shown cannot be hidden.

When a file opens, fretted instruments (guitars, basses, banjo and the like) show tablature alone, and every other track shows standard notation. Turn on a track's clef to add standard notation above its tab. Keyboard tracks get a grand staff, split between the hands.

## Mixer

After its name, each track has its mixer: two buttons, **mute** (a loudspeaker crossed out) and **solo** (headphones), a **volume** slider and a **pan** knob (left to right). They start as the file sets them and change the sound as you move them, while it plays ([Playing a score](playback.md#the-mixer)); they are greyed out while nothing can play the score. They are part of the song: saving writes them into the file, and Undo takes a move back.

## Overview

The rest of each row shows the track across the whole song, from start to end, like a waveform: it is thick where the track plays a lot and a thin line where it is silent, so you can see at a glance where each instrument comes in. The mark across it is the playback position: it follows the sound while the score plays, stays where you paused, and otherwise shows where Play will start (the caret). Click an overview to move the playback there.
