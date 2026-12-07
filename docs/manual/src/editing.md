# Editing

OxiGuitar is becoming an editor. This page grows with it: today you can move around the score, select, enter and change notes, change bars, copy and paste, add and change tracks ([Tracks and notation](tracks.md)), transpose, find a fingering, add effects, chords, text and lyrics, set the score's information, undo, and find the bars that don't add up.

## The caret

A box over the page shows where the next edit goes: a beat of one voice, and on the tablature the string, framed. Click anywhere in the music to put it there, or move it with the keys, as in Guitar Pro:

| Keys | Moves the caret to |
| --- | --- |
| Left / Right | The previous / next beat, across bar lines |
| Up / Down | The string above / below |
| Home / End | The first / last beat of the bar |
| Ctrl + Home / Ctrl + End | The first / last bar |
| Tab / Shift + Tab | The next / previous staff |
| Ctrl + Up / Ctrl + Down | The previous / next track shown; with a single track on the page, the previous / next track of the song takes its place |
| Ctrl + 1 to Ctrl + 4 | Voice 1 to 4, at the same moment of the bar (or a click on the voice's box in the Player row) |

When a voice is shorter than its bar, the caret has one more place after its last beat: typing there adds a beat. Click past a short voice's last note to go there.

The page scrolls to keep the caret in view. Only the caret's voice is drawn in full ink; the other voices are greyed, so you see which notes you are editing (a PDF prints them all in black). The palette's voice buttons, 1 to 4 at its top, show which voice the caret is in. A click on a track's name in the Tracks tab selects that track and moves the caret to it; the selected track's name is highlighted.

## Selecting

Hold **Shift** with the arrows, Home or End, or Shift + click, to select from where the caret was. **Ctrl + Shift + Left / Right** selects bar by bar. Within one voice of one staff a selection is a run of beats; once it reaches another track it takes whole bars of every track in between. **Ctrl + A** (Edit → Select All) selects everything, and **Escape** drops the selection.

## Entering notes

Type at the caret, with Guitar Pro 8's keys:

| Keys | Does |
| --- | --- |
| 0 to 9 | Puts that fret on the caret's string. Two digits in a row, within a second, make one fret (1 then 2 is fret 12); a fret past the instrument's last is not taken |
| R | Makes the beat a rest |
| − / + | Makes the beat longer / shorter, from a whole note to a sixty-fourth |
| Shift + . / Ctrl + . | Dots the beat once / twice; again takes the dots off |
| L | Ties the note on the caret's string to the note before it on that string (or unties it) |
| Shift + L | Ties every note of the beat before into the caret's beat (or unties them) |
| Backspace (or Delete) | Deletes the note on the caret's string; a beat left without notes becomes a rest |
| Shift + Delete | Deletes the beat, or the selected beats |
| Ctrl + Insert | Inserts a rest as long as the caret's beat, before it |
| Alt + Shift + Up / Down | Moves the note a semitone up / down on its string |
| Alt + Up / Down | Moves the note to the string above / below, at the same pitch, skipping strings the beat already uses |
| Enter | On the standard staff, puts a note at the caret's line or space (see below) |
| Ctrl + Shift + Delete | Clears the beat, or the selected beats: rests of the same length, without effects |
| Alt + 1 to Alt + 4 | Moves the beat to voice 1 to 4, at the same moment of the bar |
| Right, at the very end | Adds a bar after the last, in its time and key |

**On the standard staff**, click a line or a space: the caret marks it, and Up / Down move it a step at a time. **Enter** puts a note there, in the bar's key (on a line or space the key signature sharpens, the note is sharp); on a guitar it goes on the string where its fret is lowest, nearest the caret's string, and the caret moves to that string. A semitone up or down with Alt + Shift + Up / Down gives the notes the key leaves out. Clicking the tablature, or Tab, takes the caret back to the strings.

The **Edit** menu has the same commands and a few more, in a **Beat**, a **Bar** and a **Track** submenu. **Beat** has Insert Beat, Delete Beats, Clear Beats, Clear Bar, Move Beat Left / Right (it swaps places with its neighbour in the bar), Move Beat to Voice (into a voice that has room at that moment: a rest of its length takes its place), and Remove Unused Voices (voices after the first that hold no notes, in every bar of the track).

**File → New** (Ctrl + N) starts a new score: one bar of 4/4 at 120 and a steel-string guitar in standard tuning. Pressing Right at its end adds a bar. Save asks where to put it the first time.

A beat added after a voice's last beat is as long as the beat before it. Typing into a voice that the bar doesn't have yet starts that voice. Note lengths, dots, semitones and deleting beats act on every selected beat when a run of beats is selected.

The palette's **Note** group works too: the whole to sixty-fourth note buttons set the beat's length, and Rest, Dotted Note, Double-Dotted Note and Tie do what their keys do. They light up to show the caret's beat: its length, its dots, whether it is a rest, whether its note is tied.

A tied note always plays the fret of the note it continues: change that note and its ties follow. Notes of a drum track are drum sounds, not frets: see [Drums](#drums).

Every change can be undone. After typing, the bars that don't add up are checked again (see below).

### Drums

A drum track is written on a drum staff, and each line or space holds the drums the usual kit layout puts there: the bass drum in the bottom space, the snare in the third, the toms between, the hi-hats above the staff and the cymbals on top. Move the caret onto a line or space (click it, or Up and Down), then:

- **Enter** puts the first drum of that line or space on the beat, and **1** to **9** the first to ninth, as Guitar Pro 8 does: on the snare's space 1 is the snare, 2 the side stick, 3 the electric snare and 4 the hand clap; on the hi-hats' space 1 is closed and 2 open.
- A beat holds one drum on each line or space: typing another there replaces it, and drums on other lines join it (kick and hi-hat together).
- **Backspace** or **Delete** takes away the drum on the caret's line or space.

| Where | 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- |
| Space over the first ledger line above | Splash | China | | |
| First ledger line above | Crash 1 | Crash 2 | | |
| Space above the staff | Closed hi-hat | Open hi-hat | | |
| Top line | Ride | Ride bell | Ride 2 | High tom |
| Top space | High-mid tom | Tambourine | Cowbell | |
| Fourth line | Low-mid tom | Low tom | | |
| Third space | Snare | Side stick | Electric snare | Hand clap |
| Middle line | every other General MIDI drum, by number | | | |
| Second space | High floor tom | | | |
| Second line | Low floor tom | | | |
| Bottom space | Bass drum 1 | Bass drum 2 | | |
| Space below the staff | Pedal hi-hat | | | |

**Drum tablature** shows each drum as its General MIDI number, on six lines: cymbals and rides on the first, hi-hats on the second, toms on the third, snares and the rest on the fourth, floor toms on the fifth and bass drums on the sixth. Turn it on with the drum track's **TAB** button. On the tablature, type a drum's number, two digits one soon after the other (3 then 8 for the snare): it goes on its own line, whichever line the caret is on. Backspace takes away the drum on the caret's line.

The **Note** tab names the drum on the caret's line or space ("Note · Acoustic Snare (38)"), and its **Drum** list changes it to any General MIDI drum, keeping its effects. Rests, note lengths, dots, tuplets, voices, copy and paste work as on any track. The Note tab's effects (accents, ghost notes and the rest) go on every drum of the beat: put a drum that needs one of its own in another voice, as drummers' parts often have the hands in voice 1 and the feet in voice 2.

### Tuplets

**/** (or the palette's **Triplet**) makes the beat a triplet, three in the time of two, or takes it out of one; with a run of beats selected, all of them. **Custom N-tuplet** (in the palette) asks for any grouping, *n* notes in the time of *m*, with the usual *m* filled in as you change *n*: 5 to 7 in the time of 4, 9 to 15 in the time of 8, and 2, 4 and 8 in the time of 3, 3 and 6. A beat added after a tuplet's last beat is in the same tuplet, so typing on fills it.

## Bars

The bar commands work on the caret's bar or, with a selection, on its bars.

| Keys | What they do |
| --- | --- |
| Insert | Inserts an empty bar before the caret's, in its time and key |
| Ctrl + Delete | Deletes the caret's bar, or the selected bars, from every track (never the last bar left). A tempo change in them moves to the bar after them, so the music after them keeps its tempo |
| [ and ] | A repeat opens at the bar, or closes at it (played twice); press again to take it away |
| \| or Alt + Shift + L | Free time: the bar has no time signature to add up to |
| Ctrl + K, Ctrl + /, D, Shift + Insert | Shows the **Bar** tab on the right |
| Double-click on a time signature | Shows the **Bar** tab for that bar |

The **Bar** tab on the right (Ctrl + K, Ctrl + /, D and Shift + Insert show it too) shows what the bar carries, and changes any of it as you use it, each change a step to undo. With several bars selected it changes all of them, and says so. The section's letter and name are set when you press Enter or move to another field:

- **Time signature**, **key** and **feel** change from this bar until the next bar that had another, as Guitar Pro changes them. A tempo change inside a bar stays at the same point of the bar when its time signature changes.
- **Clef** changes the caret's track from this bar until its next clef. A guitar's staff sounds an octave below the written notes, and it keeps doing so in any clef (its bass clef has the small 8 too). Drum tracks keep the drums' clef.
- **BPM** is the tempo from the start of the bar: in the first bar, the song's tempo.
- **Repeats**: **Opens** and **Closes** (and how many times it is played).
- **Alt. ending** 1 to 8, **Section** (a letter and a name; empty for none), the double bar line (its symbol), **Free time**, and the **Directions**, read as the page draws them: the segno, double segno, coda and double coda as their symbols; Fine; "Al" and a coda (to the coda); "D.C." and "D.C. al" a coda or Fine; "Da" and a segno, alone or "al" a coda or Fine.
- **Colours**: **Line** colours the bar's lines and notes, **Fill** tints the bar behind them, as lightly as a selection. Click either to open a colour wheel: drag around it for the colour and out from its centre for how strong it is, and use the slider under it for how bright. **Auto** takes the colour away. With **All tracks** ticked a colour goes on every track (and takes off what each track had of its own there); without it, only on the caret's track, where it wins over the one for every track. Colours are saved in the `.oxg` file beside the score, since no score format holds them.

The palette's **Repeat Start**, **Repeat Close**, **Free Time** and **Double Bar Line** switch those at once, and light up when the caret's bar has them; **Triplet** lights up on a triplet beat.

## Fitting bars to a new time signature

You wrote a song in 4/4 and it turns out to be in 3/4, or 6/8 that reads better in another meter. Change the time signature first (the **Bar** tab changes it from the bar until the next change): the bars that no longer add up turn red. Then **Fit Bars to Time Signature…** fits them, in one of two ways:

- **Re-bar** (notes keep their lengths): the music flows across the bar lines, as if you had written it in the new time signature from the start. A note that now crosses a bar line becomes two notes tied across it (the first keeps what is struck, such as an accent, a text or a chord; the last keeps a hammer-on, pull-off or slide to the next note). Bars are added or removed at the end of each passage, in every track, so 4/4 to 3/4 turns three bars into four. The song sounds the same.
- **Stretch** (each bar keeps its notes): every red bar keeps its notes, scaled to fill its time signature, and the bars stay where they are. Where no plain note value fits, it uses a tuplet: 3/4 to 4/4 turns three quarters into a half-note triplet, and 4/4 triplet eighths in 3/4 become plain sixteenths. The tempo stays as it is, so a stretched bar plays as long as its new time signature.

There are two ways in:

- **Tools → Fit Bars to Time Signature…**: the whole song.
- **Right-click on the page → Fit Bars to Time Signature…**: the selected bars, or the caret's bar when nothing is selected.

Either way it works on every track, and only on bars that don't add up: the rest of the song stays exactly as it is. It is one step for Undo.

Re-barring keeps a bar line wherever the song's structure needs one: at a repeat sign, an alternate ending, a section, a direction (segno, coda, fine and the jumps), a double bar line, and a change of time or key signature. Each passage between them is re-barred on its own; when its music doesn't fill its last bar, that bar is left short and stays red, so you see where the phrase didn't fit (8 bars of 4/4 are 10⅔ bars of 3/4). Tempo changes keep their moment in the music; lyrics stay on their notes (tied notes aren't sung). A first bar shorter than its time signature and than the bar after it is a pickup, and stays as it is.

## Finding chords for a melody

**Harmonize…** finds chords for the music and writes them above the caret's track, each with its diagram, as if you had entered them with the chord builder. You can then change any of them, and hear them by ticking **Play chords** in the **Track** tab ([Playback](playback.md)).

- **Tools → Harmonize…**: the whole song.
- **Right-click on the page → Harmonize…**: the selected bars, or the caret's bar when nothing is selected.

The caret's track is taken as the melody. A small dialog asks four things, and has a tickbox:

- **Which chords:** major, minor and diminished chords only, or sevenths and suspended chords too (maj7, m7, 7, m7(b5), sus4, 7sus4). Sevenths come only where the notes spell them out.
- **How often:** one chord a bar at most, or changes in the middle of a bar where the notes ask for one (in 4/4, 2/2, 6/8 and 12/8).
- **The chords already there:** replaced, or kept. Kept chords stay exactly as they are and the new ones are fitted around them, so you can write the chords you are sure of and let OxiGuitar fill in the rest.
- **What it listens to:** every track but the drums, or this track only. What the other tracks play (a bass line, a rhythm guitar) tells it far more surely which chord belongs where: chords found for a melody alone are a suggestion, and chords found for a full arrangement are mostly the ones the band plays. Choose this track only when the other tracks would mislead it, such as a part that isn't meant to go with this one.
- **Harmonize the whole song:** ticked, every bar of the song gets chords, whatever is selected; unticked, only the selected bars (or the caret's bar). It starts ticked from the Tools menu and unticked from the right-click menu.

A chord is written where the harmony changes, on a beat that starts there. Rests before the music starts and after it ends get no chord. On a guitar, bass or any track with strings each chord gets the easiest shape for the track's tuning and capo; other tracks get the name alone. Chords are named as they sound: on a guitar tuned a semitone down, a C shape is written B. It is one step for Undo.

The chords are found **in the key of the bars' key signature**, and their names are spelled as that key spells them. Most tabs leave the key signature at C whatever the music: if the footer says the notes fit another key better, run **Tools → Infer Key Signatures** first ([Tools](tools.md)) and harmonize again.

OxiGuitar learned which chords follow which, and which notes sound over which chord, from 909 pop songs (the POP909 dataset), so its taste is pop's: expect the chords a songbook would give, not a jazz reharmonization.

## Copy, cut and paste

OxiGuitar keeps its own clipboard: copying and pasting work inside OxiGuitar, not with other programs.

- **Copy** (Ctrl + C) copies the selected beats or, with nothing selected, the beat at the caret. A selection across tracks copies whole bars of each selected track, with what the bars carry (time and key signatures, repeats, sections, tempo changes).
- **Cut** (Ctrl + X) copies, then takes the beats out of their voice, or the bars out of every track.
- **Paste** (Ctrl + V) puts what was copied in at the caret, or at the start of the selection. Beats take the place of what the caret's voice holds from there on, as long as they last, and run on over bar lines: each bar is filled to its time signature and the rest goes into the next bars, a note that a bar line cuts going on as a tied note. Eight bars of beats pasted at the start of a bar land bar for bar. Bars are added at the end of the song when needed, and what the pasted beats don't cover of the last beat they replace stays as rests. Other voices and tracks don't change. Bars copied with Ctrl + C go in as new bars before the caret's bar, in every track: the tracks that were copied, from the caret's track down, get their bars, and the others get bars of rests.

### Whole bars

- **Copy Bars…** (Ctrl + Shift + C) copies every bar the selection touches, whole, even where the selection covers only part of a bar: from half of bar 2 to the second beat of bar 3 copies bars 2 and 3. Without a selection it copies the caret's bar. A small dialog asks whether to copy them from only this track or from all tracks. The bars keep what they carry (time and key signatures, repeats, sections, tempo changes), and each track's bars remember which track they came from.
- **Cut Bars…** (Ctrl + Shift + X) copies the same way, then takes those bars out of the song. Bars belong to every track at once, so they go from every track, even when only this track's were copied.
- **Paste Bars…** (Ctrl + Shift + V) puts the copied bars in as new bars, before or after the selected bars (or the caret's bar), for only this track or for all tracks. With all tracks, each track gets back the bars copied from it, and a track that wasn't copied gets bars of rests. With only this track, it gets its own copied bars (or the first copied track's) and the other tracks get bars of rests.

Beats and bars paste into any track. Between a drum track and a pitched one only the rhythm carries over, as rests. Notes on strings the track hasn't got are left out. Chord names go with their diagrams.

The **Song** tab's **Structure** lists the score's sections; click one to move the caret to its bar.

## Transposing

**Transpose…** moves notes up or down, by semitones or by **steps of the key**, which keeps the music in its key (C, D, E up a step in C major become D, E, F). There are three ways in:

- **Right-click on the page → Transpose…**, or **Tools → Transpose Selection…**: the selection, or the caret's beat when nothing is selected. A right-click outside the selection first moves the caret there.
- **Right-click on a track's name → Transpose…**: the whole track.
- **Tools → Transpose…**: every track, with the key signatures.

Up is a positive number, down a negative one. **Keep the fingering** keeps each note on its string and moves its fret; otherwise each note goes to the fret nearest the one it had, so a run stays where your hand is. Notes that no string can play any more are left out, after a question saying how many. Drum tracks are never transposed. Undo brings everything back.

## Finding a fingering

**Find Fingering** gives every note a string and fret again, so the passage is as easy to play as OxiGuitar can make it: tabs found online often put notes where no hand would. It runs at once, as one step for Undo. There are three ways in, as for Transpose:

- **Right-click on the page → Find Fingering**, or **Tools → Find Fingering for Selection**: the selection, or the caret's beat when nothing is selected. The notes just before and after stay as they are, and the new fingering joins them.
- **Right-click on a track's name → Find Fingering**: the whole track.
- **Tools → Find Fingering**: every track.

It looks at the whole passage, not one note at a time, and picks the way through it that asks least of the left hand:

- **Shapes a hand can hold**: four fingers, the index barring a fret, no finger behind a lower one, a stretch of four frets (five from the seventh fret up). The thumb takes a bass note on one of the two lowest strings only in chords, and other fingers barre only when nothing else fits.
- **Little movement along the neck**: moving within two or three frets costs little, longer shifts cost more, and more again the faster the music. A repeated figure comes out with the same fingering.
- **Few skipped strings** between single notes, and **the bass within reach**: a note still ringing keeps its string and its finger, so the melody is fingered around it.
- **The chord diagram**, where the beat has one: its strings and frets.
- **Hammer-ons, pull-offs and slides stay on one string**, and a tied note stays on the string of the note it continues. A hammer, pull or slide whose next note on its string isn't the very next beat keeps its place.
- **Bends, vibrato, slides and trills stay off open strings**, since the left hand plays them (a note already open keeps its place).

No part of the neck is preferred for its own sake: open strings and high frets are as good as any, as long as getting there is comfortable. Every note keeps its pitch. A harmonic stays the same harmonic: a natural harmonic may move to another string and fret that sounds the same note, and the other kinds keep their pitch and their distance (a tapped harmonic's touched fret moves with the note).

Where no hand can play a beat comfortably, the beat gets a text saying why: **Hard: stretch** (the notes spread wider than a hand reaches), **Hard: fingers** (more notes than fingers) or **Hard: shift** (a jump of seven frets or more in an eighth note or less). A text of your own is never replaced; the next Find Fingering takes its own texts away where the beat is no longer hard. Drum tracks are left as they are. A tie that continues nothing (some files have them, after a rest or on another string) becomes a plain note, as it can no longer be heard as a tie.

Files from formats that hold no tablature (MusicXML and MIDI files) are fingered the same way as they open, so their tab shows at once; no text is written then.

## Effects

Every effect of Guitar Pro's tablature has a key and a tool in the palette's **Effects** group. Pressed once, an effect goes on; pressed again, it comes off. A note effect goes on the note on the caret's string, and does nothing if that string has no note in the beat; on a staff without strings it goes on every note of the beat. A beat effect goes on the caret's beat. With a selection, both go on every note (or beat) selected, unless all of them have it already: then it comes off all of them. Rests take no effects. The tools light up when the caret's note or beat has their effect.

Guitar Pro 8's keys, and a few of our own for effects it gives none (the effect's first letter, with at most one modifier):

| Keys | Effect | On |
| --- | --- | --- |
| X | Dead note | Note |
| O | Ghost note | Note |
| ; / : | Accent / heavy accent | Note |
| ! | Staccato | Note |
| H | Legato: a hammer-on or pull-off to the next note | Note |
| ( | Left-hand tapping | Note |
| S | Legato slide | Note |
| Alt + S | Shift slide | Note |
| Shift + S | Slide out downwards | Note |
| V | Vibrato | Note |
| P / Shift + P | Palm mute on the note / on every note of the beat | Note |
| I | Let ring | Note |
| Y | Natural harmonic | Note |
| Ctrl + Alt + Y | Artificial harmonic (an octave up) | Note |
| Alt + P | Pinch harmonic | Note |
| Alt + T | Tapped harmonic (12 frets up) | Note |
| N | Trill with the next note of the key (up the string, or down it at the last fret), in thirty-seconds | Note |
| B | The bend editor | Note |
| " | Tremolo picking, in thirty-seconds | Beat |
| T or ) | Tapping | Beat |
| $ | Slap | Beat |
| < | Fade in | Beat |
| G / Ctrl + Alt + G | Grace note before the beat / on the beat | Beat |
| Ctrl + D / Ctrl + U | Brush down / up, over a sixteenth | Beat |
| Shift + D / Shift + U | Pick stroke down / up | Beat |
| Ctrl + Alt + W | Wide vibrato with the whammy bar | Beat |
| Ctrl + Alt + V | The whammy bar's editor | Beat |

Popping and the semi-harmonic have tools in the palette but no keys. Slides into and out of a note have no tool: the Note tab's **Slide in** and **Slide out** set them (Shift + S still slides out downwards). A note slides in one way and out one way: another slide on the same side takes the place of the first. A note has one harmonic: another kind takes its place. A grace note is a thirty-second, as Guitar Pro writes them, and takes no time in the bar.

One palette tool stands for each family of marks: **Grace Note** (before the beat; the Note tab puts it on the beat), **Arpeggio** (up), **Brush** (down), **Pick Scrape** (down) and **Ornament** (a turn; the Note tab picks an upper or lower mordent, a turn or an inverted turn). The tool lights up when the beat or note has any of its family, and a click then takes that one off. **Legato** is the hammer-on and pull-off: it is played as one and drawn as one arc over every run of legato notes on a string. Tick View → Settings → Viewer → **Distinguish hammer-ons and pull-offs** to split a run where it turns up or down the neck, with an H or a P over each arc.

The palette's **dynamics**, ppp to fff, set the dynamic of the caret's beat, or of every selected beat (rests too), and its notes play at it. They have no keys. View → Dynamics shows them on the page.

### The rest of Guitar Pro 8's notation

Every other tool of the palette works too (v0.17); they have no keys, as in Guitar Pro, and the palette's search finds them ("mordent", "8va", "barre"). Like the effects, each goes on the caret's note or beat, or on every one selected, and a second press takes it off.

- **Over several beats**: **Crescendo** and **Decrescendo**, the **8va**, **8vb**, **15ma** and **15mb** lines, **Extended Barre** (at the lowest fret the notes use; the Note tab changes the fret and makes it a half barre), **Slash** notation and **Force Groups** (equal tuplets bracketed as one group). How a beat's beam joins the next (automatic, forced, broken, or its secondary beams broken) is the Note tab's **Beaming**. A slur that a file brings is drawn and kept.
- **On a note**: **Ornament**, **String Number**. **Left-Hand Fingering** steps through the fingers, one press each (the Note tab picks one directly). The pick strokes and the right-hand fingers' buttons (p, i, m, a) come with the picking plugin, which also plays them; without it, Shift + D, Shift + U and the Note tab still write them.
- **On a beat**: **Fermata** (at the beat's moment, for every track; the Note tab makes it short, medium or long), **Sustain Pedal** (down, then up, then off; on a selection, down at its start and up at its end), **Arpeggio**, **Rasgueado** (the Note tab picks one of Guitar Pro's eighteen patterns), finger and thumb **Golpe**, **Pick Scrape**, **Dead Slap**. The Note tab sets an arpeggio's and a pick scrape's direction.
- **Vibrato and fades** have their own plugins, which put their tools on the palette: the vibrato plugin's **Vibrato** and **Wide Vibrato** give a note's vibrato its depth, speed and randomness, and the volume plugin's **Fade In**, **Fade Out** and **Volume Swell** draw the volume across a beat. Without them, V, Ctrl + Alt + W and < still write a vibrato, the whammy bar's wide vibrato and a fade in, and the Note tab writes every kind; files keep them either way.
- **Accidentals**: **Double Flat** to **Double Sharp** write the note with that accidental where one names it (C sharp as D flat). A file's own spellings are kept where they differ from the ones OxiGuitar would choose.
- **Single** and **Double Repeat Sign**: the bar (or the bar and the next) repeats the bar (or two bars) before it: they are copied in and the sign is drawn in their place. Pressing it again, or changing a note in the bar, takes the sign off and keeps the music.
- **Nested N-tuplet** puts a tuplet inside the one the selected notes already have.

How each one sounds is on the [Playback](playback.md#how-the-marks-sound) page.

### Wah-wah

Wah-wah marks are written with the Wah-wah plugin, which adds **Closed Wah-Wah** and **Open Wah-Wah** to the palette's Effects. Its manual covers them ([Plugin manuals](official-plugins.md)). A wah mark in a file you open is drawn without the plugin too; the tools and the sound need it.

### Tools that plugins add

A plugin can add buttons to the palette and entries to the menus. Unless its author chose otherwise they are in the palette's **Plugins** section and in the **Plugins** menu, between Tools and Help, which hold nothing of OxiGuitar's own. A plugin may instead use one of the palette's sections or a section of its own, and any menu, the right-click menus of the page and of a track included, or a menu of its own. A palette button of a plugin does its work at a click, as a menu entry does, and may open a dialog of the plugin's. Its tooltip names it and the palette's search finds it. What such a tool changes in the score is one step for **Undo**. A plugin can also keep marks and data of its own on beats; they follow the beat when you copy or move it, and are saved beside the score ([Saving](saving.md)).

### Multivoice

**Multivoice** (**Ctrl + M**, or Edit → Multivoice) works on all four voices at once: every voice is drawn in full ink, **Left** and **Right** step through every moment any voice has a note or rest, landing on that voice's beat (the caret's own voice when several start together), and **Up** and **Down** move onto the voice whose note is on that string. Typing, effects and the Note tab act on the voice the caret is in. **Ctrl + 1** to **4** pick one voice again and leave Multivoice.

### Design Mode

**Design Mode** (Edit → Design Mode) sets how many bars each line of the Page and Parchment layouts holds. Each line shows its number of bars at its left. Right-click on a bar: **One Bar More on This System**, **One Bar Less on This System**, or **Automatic Layout from Here** (lines from there on hold as many bars as fit). The lines before it keep the bars they show. A line that can't hold the bars set for it holds as many as fit, and its count turns red. With one track shown, the layout is that track's; with several, the score's. A .gp file keeps them, as Guitar Pro does. Each change is one step to undo.

### Bends and the whammy bar

**B** (or the palette's **Bend**) opens the **bend editor** for the note on the caret's string; **Ctrl + Alt + V** (or **Whammy Bar**) opens it for the beat's whammy bar. Pick a type (Bend, Bend and release, Release, Prebend, Prebend and bend, Prebend and release; for the whammy bar Dive, Dip, Return, Predive, Predive and dive) and a pitch from ¼ tone to 3 tones, or drag the curve's points on the grid: time across the note in twelfths, pitch up the side in quarter tones. A press on an empty grid starts a bend at that pitch. The curve has an origin, a middle held at one pitch between two places, and a destination, which is the shape a .gp file holds. **Enter** applies it, **Escape** cancels, and "No bend" takes the bend away. With a selection, the curve goes on every selected note (or beat).

### The Note tab

The **Note** tab on the right shows the note on the caret's string and its beat, and changes them. The tickboxes switch effects as their keys do (on a selection, on every selected note or beat). The drop-downs and numbers set what the keys only start at a default: the accent, how the note slides in and out, the harmonic and how far up an artificial or tapped harmonic sounds, the trill's speed (sixteenths, thirty-seconds or sixty-fourths) and the fret it trills with, the fingers of the left and right hands, the dynamic, the speed of tremolo picking, grace notes, the brush and how long it takes, the pick stroke, and tapping, slapping or popping. **Edit…** beside the bend and the whammy bar opens their editor. On a rest only its dynamic shows. Each change is one step to undo.

A .gp file keeps trills in sixteenths only: saving a faster trill as .gp, a new one included, names it among what the file can't hold and writes it in sixteenths. A .gp5 file keeps them at any of its speeds. Either way, a trill never plays slower than thirty-seconds, so a trill in sixteenths, from a .gp file or any other, sounds like a new one.

## Chords, text and lyrics

**A** (or the palette's **Chord**) opens the **chord dialog** for the caret's beat. It shows one chord three ways, and each follows the others as you change it:

- **Name**: type the chord's name in whatever way you write chords (`Em7b5`, `Em7-5`, `Eø`, `Cmaj7`, `C△7`, `CM7`, `F-`, `Fmin`, `G°7`, `D+`, `C7(b9)/E`). The arrow beside it lists every name the diagram's notes can take, one for each note taken as the root ("x 2 3 2 3 x" is Bm7b5, F6(b5)/B, Dm6/B and so on). While the diagram is empty it lists the track's chords instead, to use one again.
- **Voicing**: the frets in inline notation, low string first, **x** for a string that isn't played: `x 0 2 2 1 0`, or `x02210` when no fret has two digits. You can type it from the low string up; strings you haven't reached are not played. The arrow lists the ways to play the name on the track's strings, with its tuning and capo, easiest first.
- **The diagram**: click on the grid to place or take away a note, above a string to make it open (a circle) or not played (×). The number beside it is the grid's first fret; raise it to work higher up the neck.

When you type a name, the diagram becomes the easiest way to play it, unless it already plays that chord. When you change the diagram or the voicing, the name stays if it is one of the names for those notes, and becomes the first of them otherwise. A name OxiGuitar can't read as a chord ("Am7 (my way)") is kept as typed, with whatever the diagram holds.

**Style** chooses how chord names are written: **Popular** (Am, Cmaj7, Em7b5, Gdim7, Daug), **Jazz** (A-, C△7, Eø7, G°7, D+), **Compact** (Am, CM7, Eø, G°7, D+) or **Custom**, which changes nothing and keeps names as you type them. Names in the dialog are shown in the style, and **Apply** rewrites every chord of the song in it, as one step for Undo. Only what follows the root is rewritten, and a chord the style has no entry for stays as it is. The styles are yours to change: see [chord styles](#chord-styles) below.

**Add diagram** off keeps the name alone, without its frets. OxiGuitar remembers the style and this tickbox for the next chord. On a rest, or after the voice's last beat, a chord with a diagram puts its notes in the beat. To take a chord off a beat, clear both Name and Voicing and press OK. Enter is OK, Escape cancels. The palette's **Chords** opens the same dialog. To hear a track's chords as you play, tick **Play chords** in its Track tab ([Playing a score](playback.md#playing-the-chords)).

### Chord styles

The styles live in `settings.json` ([where it is](plugins.md)), under `chord-styles`, and OxiGuitar always reads them from there (change the file while OxiGuitar is closed, as it is read at start). Each style is a name and a list of entries: on the left a kind of chord, on the right what the style writes for it.

```json
"chord-styles": {
  "Compact": { "m7b5": "ø", "aug": "+", "maj7": "M7" },
  "Custom": {}
}
```

The left side can be written in any way OxiGuitar reads chords, with or without parentheses: `m7b5`, `m7(b5)`, `-7b5` and `ø` are the same entry. It is compared with everything after a chord's root (and before a bass note) as a whole, so `maj7` does not change `Cmaj7#11`; give that chord an entry of its own. Add a style by adding a name; delete `chord-styles` to get OxiGuitar's four back. The style and the tickbox you last used are kept under `chord`.

**Shift + T** (or the palette's **Text**) sets the text above the caret's beat; empty takes it away. Text another voice holds is drawn above the staff the same way: if the caret's beat has no text of its own, the dialog shows and changes the text of another voice that starts while the caret's beat lasts, so a text Guitar Pro saved on voice 2 is changed or removed from voice 1 too.

**Lyrics are typed on the page**, as in MuseScore. Put the caret on a note and press **Ctrl + T** (or the palette's **Lyrics**): a small field opens under the beat. Type the syllable, then:

| Keys | Does |
| --- | --- |
| Space | The next note: the syllable ends a word |
| − (hyphen) | The next note: the word goes on ("Hel-" then "lo") |
| Backspace, in an empty field | The note before |
| Down / Up | The next verse / the verse above, on the same note (up to five, as Guitar Pro) |
| Enter or Escape, or a click elsewhere | Done |

A syllable already there shows in the field, to change; an empty field leaves the note without one. Lyrics go on the notes of the track's first voice, on its first staff; a tied note continues the syllable before it, and rests and grace notes get none. Every syllable is one step to undo.

Lyrics are kept as Guitar Pro keeps them, and a file's lyrics follow its rules on the page: a space or a hyphen starts the next syllable, each further space or hyphen leaves a note empty, a plus joins two words on one note ("got+to"), and text in square brackets ("[Verse 2]") is a note to yourself, not shown.

The Note tab shows the beat's chord and text, with **Edit…** to change them.

## The song's information

The **Song** tab, the first of the tabs on the right, holds the score's information, in Guitar Pro's order: title, artist, subtitle, album, words, music, copyright, transcriber, notices and instructions. Type in a field; it is set when you press Enter or leave the field, as one step to undo. The title, subtitle and artist show at the top of the page and of a PDF.

## Undo and redo

**Edit → Undo** (Ctrl + Z) and **Edit → Redo** (Ctrl + Y), or the arrows in the toolbar, undo and redo every change, as many times as you like. The menu names the change: "Undo Infer Key Signatures".

## Bars that don't add up

The **Player** row at the top shows the caret's bar after the player's controls: its number and time signature, then a box for each voice with how much it holds against the signature, as Guitar Pro 8 shows a bar, counted in the time signature's own unit (quarter notes in 4/4, eighth notes in 6/8): "2/4" for two quarters in 2/4, "1.5/4" for a dotted quarter, and *Full*, *½ beat short* or *1 beat too long*. A full voice's box is green, a short or too long one red. The caret's voice is outlined, and **Caret** says on which beat the caret's beat starts. It follows every move and every change, so it is the quickest way to see what a bar still needs while composing. The **Bar** tab, on the right, holds the bar's settings.

A bar whose beats are longer or shorter than its time signature is laid in translucent red on the page. Such bars are allowed (many files have a few); after a change of time signature, [Fit Bars to Time Signature](#fitting-bars-to-a-new-time-signature) fits them. The PDF export shows the music without the red. When a file has any, the line at the bottom of the window says how many and where the first is. **Tools → Next Bar That Doesn't Add Up** (F4, as Guitar Pro's "Check bar duration") moves the caret to the next one in the tracks shown, going round to the start. A voice that holds nothing (Guitar Pro fills unused voices with empty beats) doesn't count.
