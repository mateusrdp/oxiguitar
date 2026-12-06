# Settings, dark page and dynamics

**View → Settings…** opens one dialog for what you set once, with a tab for each part of OxiGuitar:

- **Viewer**: **Dark interface**, **Dark page**, **Paper size** (A4 or Letter, for PDFs), **Show bar numbers** (**All**, **First of row**, the default, or **None**; PDFs follow it too), **Show 4/4 as** the common time symbol **and 2/2 as** the cut time symbol, ticked for the **Score** and the **Tab** on their own, so one can show the symbol and the other the numbers and the **score text** (below).
- **Editor**: **Play the beat after each note edit**.
- **Player**: **Output**, where the sound goes ([Playing a score](playback.md#output)), and **Start with the count-in on** and **Start with the metronome on**, which are what each session starts with: the Player tab's buttons still change them while you play.

Each change applies at once and is remembered in `settings.json`; **Close** (or Escape) leaves the dialog.

## The score text

The Viewer tab lists the score's own text: the Song tab's fields (Title, Artist, Subtitle, Album, Words, Music, Copyright, Transcriber, Notices, Instructions) and the **Sections** of its Structure. Tick a field to show it on the page, untick it to hide it. Notices and Instructions start unticked; when shown, they go under the credits, one line each.

Click a field's name to change how it looks: its **font** (any font installed on your computer, or Noto Sans, the one OxiGuitar comes with), its **size** in points, **B**old, **I**talic and **U**nderline, its **alignment** (left, centre or right) and its **colour** (**Auto** is the field's usual colour). Sections are aligned in their bar and grow and shrink with the staff. The page, and any PDF you export, show the change at once; the PDF carries the fonts it uses.

If a font you picked is later uninstalled, the page uses Noto Sans in its place. A font that has no bold or italic style of its own is drawn in its regular style.

**Dark interface** switches the window's own colours between dark and light. Until you choose, OxiGuitar follows your desktop's light or dark setting (and is light when the desktop has none); once you choose, it keeps your choice. To follow the desktop again, delete `dark_interface` from the `view` part of `settings.json` ([Settings and plugins](plugins.md)).

**Dark page** shows light notation on a dark page, which is easier on the eyes at night. It changes only the screen: a PDF is always printed on a light page. The area around the page stays dark either way. OxiGuitar remembers these choices, and the rest of the View menu, the next time it starts.

**View → Dynamics** shows or hides dynamics markings such as *mf* and *pp* (hidden by default, as they clutter the page; Mateus, 20 Oct 2026). Guitar Pro 3 to 5 files store loudness per note rather than as markings, so they never show any.
