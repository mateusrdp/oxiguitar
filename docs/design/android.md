# OxiGuitar for Android (M10)

A viewer, a basic player and a workable editor for phones and tablets. Android first, iPad later. Mobile is secondary to the desktop: **the core and the SDK don't change for it**. The first release is an APK on GitHub, installed by hand or with Obtainium.

**Status (26 Dec 2026): the viewer, the basic player, what the stage needs, the editor and all that a release needs are built, in [oxiguitar-mobile](https://github.com/mateusrdp/oxiguitar-mobile). The first release waits for its key. No real phone or eInk tablet has run it yet.** "The app, as built" below says how it differs from the plan.

## Decided by Mateus (25 Dec 2026)

1. **The window is drawn by our own backend on Slint's FemtoVG renderer**, not Skia. (A phone hasn't confirmed its scrolling yet.)
2. **The core and the SDK must not change to enable mobile.** That rules out linking the plugins in, which was the recommendation below. The app uses the core's plugin host as it is: plugins are the same `.oxp` files, built for Android and carried in the APK, as in the spike.
3. **The app bundles a small, complete sound set**, on Android only: TimGM6mb, 6 MB, with all 128 General MIDI instruments and 8 drum kits. It is GPL version 2 only, so it travels as a data file of its own with its licence.
4. **First version:** the five Guitar Pro plugins, MIDI files, the MIDI sound plugin with SoundFont and SFZ, and AAudio. NAM and the other sound plugins wait until the first version shows what performs well and is comfortable on a phone.
5. **Its own repository, `oxiguitar-mobile`, for both Android and iOS**, which takes the core's crates by tag. What can't be reused as it is gets copied from the desktop app for now.
6. **An editor too**: workable, not the desktop's whole set. This replaces the first brief's "no editing".
7. **Free of Google**: no Google library or service in the app, no registration as a developer, no Play Store. The manual teaches how to install the APK.

### What the app is for (Mateus, 26 Dec 2026)

**The app is for reading on stage.** Almost everyone writes on the desktop and reads on the phone or tablet. Editing is for fine tuning and small last-minute changes. Playing is for quick checks and for scrolling by itself, with plain MIDI sound: phones aren't expected to have the power for more. So:

8. **The screen can be kept on**, playing or not: songs last longer than the time a screen stays on by itself.
9. **The page can scroll by itself**: like playing, but silent.
10. **Play doubles as Pause**, as on the desktop. (Built.)
11. **A mode for eInk tablets**, which many musicians prefer because the battery lasts a whole show. It redraws rarely, and has a colour and a monochrome choice.
12. **Several tracks can be shown at once**, to improvise over what the others play.
13. **Editing by touch** is approved as planned below, within these bounds.
14. **Tablets of 10.1 and 13 inches are the main screens**, on Android and iOS: hardly anyone reads from a phone on stage. A larger screen has room for more buttons, and uses it.

### Plugins on mobile

Mobile supports plugins, through the same host and the same files as the desktop. The limits:

| | Android | iPad |
| --- | --- | --- |
| Formats, sound, effects | Work as they are, once built for Android. The spike ran Guitar Pro, MIDI and NAM. | Not with today's host: it unpacks a plugin into the app's data folder, and iPadOS runs only code signed inside the app. It would need a change in the core. |
| Audio outputs | Not as a plugin: cpal needs the Java context, which only the app's own library has. The app opens AAudio itself. | Not looked at |
| Plugins' windows and track settings | Not shown in the first version. They are drawn for a desktop window, and Slint's interpreter adds about 6.7 MB. | The same |
| Plugins the user adds | Not in the first version. The host could load them, but nobody publishes Android builds. | Never |

The app's build makes the Android plugins from each plugin repository's release tag, so those repositories don't change either.

**Kept in mind:** Android 17 tightens what an app may load from its own folder, for apps that target it. The app targets Android 16, and only the Play Store forces a newer target. Target 37 is to be tried before it is ever raised.

### Installing without Google

From January 2027 Google starts to block, worldwide, apps from unregistered developers on certified phones (Android 8 and later, with Google's services). Doing nothing with Google means that on those phones the user either:

- turns on "Allow apps from unverified developers" in the developer options, once, with a restart and a 24-hour wait, and keeps it on, or updates fail too; or
- installs from a computer with `adb`, which needs none of that.

Systems without Google's services, such as LineageOS, aren't affected. The manual's install page has to say all this, step by step.

Building still needs Google's Android SDK and NDK, as there is no other. Nothing of theirs ships but what Android itself is.

## The app, as built

**Tablets.** What a window has room for decides, never the kind of device. A tablet is a screen whose shorter side is 600 or more logical pixels; 10.1 inches are 800 x 1280, and 13 inches 1024 x 1366.

- The music is about as large as in print at 100 %, and the same upright and turned: 3 to 6 bars of eighths in a line. A phone's is half that, as it is held close.
- Buttons are 60 pixels instead of 52, with larger icons. The bar is at the bottom also when turned. It holds as many as fit: all 16 from 960 pixels on (13 inches upright, both turned), and 13 upright on 10.1 inches, where only the four for the screen keep a second bar. Practice goes in first, as it is used while playing.
- Lists are no wider than a phone, in the corner beside Play.

**The window.** One bar of icons where the thumb is: at the bottom of an upright phone, on the right of a turned one. On a phone a second bar, for the screen or for practice, and every list come and go, and the first bar can be put away too. One second bar at a time, as each takes a line of music from the page. No title (the page has one) and no captions.

- One track or several, with the desktop's default notation. Two layouts: Vertical, as wide as the screen, and Page.
- **The place in the song is kept by bar**, not by height, so another zoom, layout or track, or a turned phone, comes back to the same line of music.
- **Recent files**: the last eight, each with its tracks and place. The app keeps the picker's lasting right to read a file (an app that hands a file over gives none) and a private copy of each. A file is read again from its place, else opens from the copy. Coming back after Android ended the app opens the copy at once.
- A start that ended while it was opening the last song isn't repeated: the next one shows the list.

**The player.** Nothing of it is loaded before the first Play, so a phone too old for it can still read songs. Only when the song's bars play is worked out with the file (at most 10 ms on a desktop, over the whole corpus): that takes the score alone.

- The core's `oxiguitar-play` is used as it is, with the MIDI plugin's `.oxp`. The transport and the sound's thread are smaller than the desktop's: a tap on the page moves, Play goes on from there, and there is no Stop beside Pause.
- The output opens on Play and closes 2.5 s after the sound stops, counted in the output's own frames, so without a timer. When it goes away (headphones came or went) the engine carries on in the next one.
- The loop is made of bars, with two ends to drag. It starts as the cursor's line of music.
- The app asks for Android's audio focus, stops for a call or another player and before unplugged headphones hand over to the speaker, and never starts again by itself. It stops when it is left or the screen is turned off: playing on would need a foreground service and its permission. None of it needs a permission.
- **Sound sets** are copied into the app's folder, as the plugin reads plain files. The app writes the plugin's own settings to pick them, for five kinds of instrument where the desktop's window has eight. An SFZ instrument is kept whole in memory: if loading one ends the app, the next start takes the picks back.

**The stage.** As planned below, with these particulars:

- **The screen** stays on while a song is open, unless the cup in the screen row is switched off. A song that plays or scrolls keeps it on either way.
- **Scrolling by itself** has the player's transport and another clock: the song's time is where it started plus the steady clock's time since, at the speed there is. It starts where Play would. A call or unplugged headphones, which stop the sound, leave it alone. The page turns when the *next* line of music no longer fits below the one that plays, if the screen has room for both; this now goes for playing too.
- **Several tracks**: a tap on a name shows it alone and closes the list; a tap on the box beside it adds it or takes it away, and the list stays. A song with one track has no boxes.
- **eInk**: a picture changes as a whole. The old page stays until every tile of the new one is drawn, and the tiles above and below the screen are drawn ahead but kept out of the window, which would draw a frame for each.
  - The line of music that plays has a bar at the screen's edge; while paused, the beat it goes on from is framed. The loop is a frame.
  - What is switched on is a filled button. Nothing lights up under a finger.
  - The wake-up for the next line is set anew each time, from the clock that is heard, so it doesn't drift. In a loop of one line there is none.
  - Black on white draws colours of the file's own in black and leaves out the tints behind bars. Colour keeps both.
  - Android is told that the window is light, or its clock and its Back would be white on white.
  - Two sheets of the Page layout have an edge drawn around them, as the space between them has their colour.

**The editor.** As planned below, with these particulars:

- **The pencil** changes the bar: on a phone Undo, Redo and the switch for the tools take the places of the screen row, the practice row and scrolling. The other buttons don't move. With the pencil off there is no caret, and a tap moves the player as before.
- **The caret** is the core's (`oxiguitar-edit`). It starts at the beat the player is at, if that is in sight, else at the first line in sight. A tap finds the beat in any voice, and the string by the nearest line. Arrows go by beats and by strings: strings are closer together than a thumb is wide.
- **Notes.** The strip has the frets up to the neck's end. On a drum track it has the numbers of the kit's elements. A staff without strings has no strip. What is written is heard with the rest of its beat, at the tempo of its place, through the player's own output, which closes 2.5 s later.
- **Rhythm.** Delete takes the note on the caret's string; on a rest it takes the rest and its time. The right arrow adds a bar after the last one, but not after an empty one.
- **Selection** goes by beats, not bars, within the caret's voice. It starts as the loop, when there is one, else as the caret's bar. The loop itself stays as it is for practice. Rhythm, rests, Delete and effects then go for all of it. What was copied can be pasted into another song.
- **Effects.** A bend goes from a tone to a semitone to none. A slide is a legato one. Bends and palm mutes are heard at once.
- **On a tablet** all fourteen tools are in one line, over the frets and the bar. On a phone they are a row that opens over the strip and scrolls.
- **Only what changed is drawn again.** The page's thread compares the new layout with the old one and gives the places that differ; only their tiles are drawn, over the old picture. On eInk a change is one new picture. The instruments stay loaded, and only the song's notes are made ready again.

**Keeping and saving work.**

- After each change the song goes to a file beside its copy in the app's folder, as the plugin interface encodes it: at most 1 MB and 4 ms over the corpus, where JSON takes 16 MB. That encoding is fixed for interface 3, and a song kept by the first version is a fixture that later ones have to open. Undo doesn't outlive the app; the work does.
- A song with work stays in the list of recent files, marked with a pencil, however many are opened after it. If its file is changed elsewhere meanwhile, the two are two songs in the list.
- Save makes the song's own format and, unless that holds everything, `.gp`. If nothing would be lost the picker comes at once. If something would, a sheet says what first, with a button for each. It also names what the reader left out of the file when it was opened, as writing over the file would lose that too. Nothing writes Guitar Pro 3, 4 and 6: they are saved as `.gp`.
- Java writes the file, reads it back and compares it. Only then does the kept work go. Android may end the app while its picker is in front, so what is to be saved waits in a file, and the next run of the app finishes it.
- "Back to the file" is one change, so it can be undone.
- The picker gives one file and no folder, so the app doesn't see a `.oxg` beside the song, and leaves it as it is. After bars were added or taken out on the tablet, the desktop may find its data at other bars.

**Tests.** The window runs without a screen on Slint's testing backend, where tests press its buttons, with an output that plays when a test says so. The emulators in CI do what only a phone has: pickers, two fingers, being ended (also in front, right after a change, and behind the picker that saves), a call, unplugged headphones, the screen's time-out, whether an output is open, and how busy the app is on an eInk screen that doesn't change.

## The release, as built

Built on 26 Dec 2026, in oxiguitar-mobile. `RELEASING.md` there has the steps and the key's commands.

- **The Release button** of oxiguitar-packages makes the tag, as for every repository, and `release.yml` in oxiguitar-mobile makes a draft with one APK, `oxiguitar-VERSION-arm64-v8a.apk`. The other repositories' shared workflow is for plugins on desktops, so it isn't used.
- **The key never meets the build.** The APK is built with a debug key, as in a pull request. Another job, which runs none of our dependencies' code, puts the release key in its place. The key is in a GitHub environment that gives it only to runs of a `v*` tag: a plain secret could be read from any branch.
- **The certificate's fingerprint** is in the repository (`android/certificate.sha256`) and from there in the manual. A release signed by any other key stops.
- **Android's number** for a version is worked out from it: 1.2.3 is 1002003. A version for which it wouldn't rise is refused.
- **What is checked** in every build: one valid signature, the ID, version, number, processor and targets, no permission, nothing of Google's in the Java code, and 16 KB pages, for the plugins' libraries too.
- **The update is tried on the ARM APK itself.** The emulators of Android 11 and later translate ARM code, which we found on the way. So CI runs the very file tablets get, on Android 11 and 16, and updates the version before to it over a running app: the page, an unsaved note and a song whose file is gone have to be there afterwards. Android 8 to 10 are tried with the x86_64 build, as before.
- **The manual** has a page to install, one to read, one to edit and one to add sounds. It names the buttons by their icons, drawn from the app's own.
- **F-Droid** is assessed in [fdroid.md](fdroid.md).

## The spike

`spikes/android/` is the smallest APK that opens `fixtures/gp/oxiguitar-test-song.gp`, draws it with our renderer, scrolls and zooms by touch, and plays it through AAudio with a sound set the user picks. The workflow "Android spike" builds it and drives it on emulators.

It uses the core's crates and plugin host **unchanged**: the released Guitar Pro 5, Guitar Pro 7-8, MIDI and NAM plugins, rebuilt for Android, load from their `.oxp` files as on the desktop. It is built twice, with Slint's own Android backend (Skia) and with a small backend of ours on Slint's FemtoVG renderer.

### What ran where

| | Emulator (x86_64) | Real device | Only built |
| --- | --- | --- | --- |
| Android 16 (API 36), both backends | yes | no | |
| Android 16 with 16 KB pages, our backend | yes | no | |
| Android 8 (API 26, the oldest we can support), both backends | yes | no | |
| arm64 APKs, both backends | no | **not yet: Mateus's phone** | yes |
| NAM with its fast engine on ARM (a two-condition change to the plugin) | no | **not yet** | yes |

On every emulator these worked: a cold start, Android's document picker (a sound set through Downloads), scrolling, playing, rotation while playing, going to the background and back, and closing with Back then starting again. The pinch was tried, and worked, on Android 16 only. The app asks for no permission.

### What was measured

The emulators have four shared cores and **no graphics card**: a processor draws every pixel of a 1080 x 2400 screen while it also runs Android and our sound. Their times show that things work and how the two backends compare. They don't predict a phone. The ranges are over three runs.

| | Skia (Slint's backend) | FemtoVG (our backend) |
| --- | --- | --- |
| APK, arm64, everything the spike carries | 21.9 MB | 17.6 MB |
| of which the app's library | 18.0 MB | 13.7 MB |
| Cold start to the first whole page, Android 8 | 0.6 to 1.2 s | 0.8 to 1.6 s |
| Cold start to the first whole page, Android 16 | 2.1 to 3.8 s | 2.6 to 5.7 s |
| Scrolling, median time between frames, Android 8 | 34 to 48 ms | 48 to 50 ms |
| Scrolling, median time between frames, Android 16 | 48 to 52 ms | 92 to 121 ms |
| Underruns in 20 s of playing | 0 to 11 | 0 to 6 |
| Underruns in 20 s with NAM on the guitar | 3 to 65 | 1 to 41 |

- **Our own drawing is fast enough everywhere**: a 512-pixel tile takes 1 to 4 ms (median), and at most two frames of a scroll showed a tile missing. What is slow above is putting the tiles on the screen without a graphics card, so scrolling has to be judged on a phone.
- **The sound costs little**: rendering takes at most 6 % of the time the sound lasts. With so little load, the underruns look like the emulator itself stalling: single callbacks took several times the sound they made.
- **AAudio** through cpal gives 48 kHz float, 13 to 27 ms a callback and 25 to 160 ms to the speaker, which the engine's clock takes off, so the cursor is where the sound is.
- **NAM** (one guitar, a standard WaveNet model) adds 17 to 59 points of load, with nam-rs, the slow engine, which is what x86_64 gets. NeuralAmpModeler-rs 4.0, about ten times faster on the desktop, **builds for Android on ARM as released**: only the plugin's own conditions leave Android out. The arm64 APKs carry it, so a phone will say.

### What we thought and what holds

| Known on 25 Dec 2026 | Checked |
| --- | --- |
| Slint 1.19.1's Android backend always draws with Skia | True. But Slint takes another backend, and its FemtoVG renderer works on Android: the spike runs one. |
| `skia-bindings` downloads prebuilt binaries unless told not to | True; the CI build used them. Building Skia from source was not tried. |
| The backend compiles a Java file with javac and d8 | True. Our own backend doesn't, but the app needs a little Java of its own whatever we choose (below). |
| rfd 0.18 has no Android backend | True. |
| cpal 0.18.2 has an AAudio host; API 26 | True. |
| Android has no system sound set | True: the MIDI plugin finds nothing until the user adds one. |
| The host loads plugins only from `.oxp` files with libloading | True, and that works on Android today. |
| The built-in plugins of plugins.md don't exist yet | True. |

### What we learned

- **Some Java is unavoidable.** The document picker answers to a method of the activity, and since Android 15 only Java hears how much of the window the system's bars cover. The spike's one class is about 100 lines. Audio focus and headphones being unplugged will add to it.
- **An audio output can't be an ordinary plugin library.** cpal's AAudio host asks for Android's Java context, which only the library Android started has. In a plugin loaded from its file it panics ("android context was not initialized", seen on every emulator). Linked into the app it works.
- **Closing with Back keeps the process.** Android then runs our entry point again in it, and a plugin refuses to start twice. The plugin host must live as long as the process, not the window.
- **Android 17 (target API 37) refuses to load, through Java's `System.load`, a native library from a writable file.** Our host loads with `dlopen` from the app's own folder, which works at target 36. We haven't tried target 37, and the direction is clear.
- Libraries stay uncompressed in the APK, aligned to 16 KB, and are used from there. No Gradle: `build-apk.sh` calls cargo, javac, d8, aapt2, zipalign and apksigner.
- Engraving, not Android: in narrow systems a "P.M." can land on the top string's fret number (visible in the test song at phone width).

## The options, as they were put to Mateus

Kept for the reasons behind them. What he chose is at the top.

### 1. Skia, or something else?

| | Skia, as an exception | Our backend on FemtoVG |
| --- | --- | --- |
| Pure Rust | No: about 4.3 MB of C++, prebuilt by others | Yes, over the system's OpenGL ES |
| Code of ours | None | About 400 lines, one `unsafe` block and one `unsafe impl` for EGL |
| Upkeep | Slint's | Ours: it uses Slint's internal crates at an exact version, as the desktop app does, and is checked on each Slint upgrade |
| Missing | Nothing | Text input, clipboard, mouse and long press; a viewer needs only the last, for menus, if at all |
| F-Droid | Skia's prebuilt binaries are likely a blocker | Nothing special |
| iPad later | Slint's own backend, with Skia | Another renderer: OpenGL ES is deprecated there. Slint has a FemtoVG one over Metal (wgpu), not tried |

**Recommendation: our backend, if it scrolls as smoothly as Skia on your phone.** On the emulators Skia is a little faster on Android 8 and about twice as fast on Android 16. If a real graphics chip shows the same gap, take Skia. Changing later is cheap: the rest of the app doesn't know which one draws.

Either way, about 100 lines of Java are a second, small exception to pure Rust.

### 2. Plugins: linked in, or libraries in the APK?

| | Linked into the app | A library each, loaded by the host |
| --- | --- | --- |
| Size (GP 7-8, MIDI, AAudio; uncompressed) | 2.5 MB | 4.1 MB |
| All five Guitar Pro readers instead of one | about 0.2 MB more | about 0.9 MB more for each |
| Core | The host accepts a plugin's table directly, beside `.oxp` files | The host loads a library by name from the APK, beside `.oxp` files |
| SDK | A started plugin is kept per plugin type; today it is one per library, so two linked plugins collide | A new, generic way to hand a plugin Android's Java context, for the audio output |
| Plugin repositories | A new SDK tag each, no code | An Android build and release file each; the audio output also changes |
| Interface | Unchanged (3.3) | A new minor version |
| ADR 0012 | Kept: the core still names no plugin. The app's repository lists the ones it links, as the packages do | Kept, in the same way |
| iPad | Works as it is | Apple takes only libraries wrapped as signed frameworks, one for each |
| Plugins added by the user | No | Possible later on Android, never on iPad |

**Recommendation: linked in**, as plugins.md already says for mobile. It is smaller, it is the only one where the audio output works without a new interface version (decided on 20 Dec 2026: the interface doesn't change now), and it is the same on the iPad. Cost: a change in the SDK and the host with its tests (an estimated 250 lines), then a core release and one release of each plugin the app uses, at most three at a time.

### 3. Sound

| | The user picks a set at first start | We bundle a small one |
| --- | --- | --- |
| First Play | Silent until they find a SoundFont, download it and pick it | Works |
| APK | As it is | 5.4 to 40 MB more |
| Standing decision | Kept | Changed, for Android only |

The free General MIDI sets we know:

| Set | Size | Licence | Note |
| --- | --- | --- | --- |
| TimGM6mb | 6.0 MB (5.4 compressed) | GPL, version 2 only | What the emulators played |
| MuseScore General Lite | 40 MB | MIT, parts public domain or CC0 | SoundFont 3: decoded at first use, 6.6 s on two desktop cores, and kept decoded |
| FluidR3 | 148 MB | MIT | Too large whole; a cut-down one would be work of ours |

**Recommendation: bundle TimGM6mb, and let the user pick a better one.** On the desktop OxiGuitar plays out of the box because the system has a set, and Android has none. The doubt is the licence: "version 2 only" is not compatible with our GPL-3.0 code. The set would travel as a separate data file, not as part of the program, which is commonly treated as allowed, but that is a legal reading and yours to accept. If you would rather not, MuseScore General Lite is the clean one, for 40 MB.

### 4. Which plugins come first?

- **All five Guitar Pro readers**: linked, the other four cost about 0.2 MB together. The corpus gate needs GP5 and later.
- **MIDI**, and an **AAudio output** (a new plugin of a few lines over `oxiguitar-audio-cpal`).
- **NAM: not in the first version.** Whether a phone can afford it is still open until yours answers. Even if it can, NAM needs amp models from the user, a screen to pick them for each track (its own is Slint for a desktop window, and the interpreter that shows it adds about 6.7 MB), and the `.oxg` file beside the song, which Android's picker doesn't give along with the song. Its two-condition change for Android can go in any time.

**Recommendation: those seven.** Cost: one new small repository, for AAudio.

### 5. Where the app lives, and its ID

| | A crate in the core | Its own repository |
| --- | --- | --- |
| Plugins linked in | The core would name plugins and depend on repositories that depend on it by tag | Depends on the core and the plugins by tag, as plugins do |
| Shared code | Reads the app's modules directly | The window-free ones it needs (tiles, cursor, transport) move to a core crate it can use by tag |
| CI | Every core pull request builds for Android too | Only its own |
| Releases | With the desktop's: a release for every core version | Its own versions, from the same Release button |
| Obtainium | Must pick the APK out of the desktop's files | A repository with only APKs |

**Recommendation: its own repository, `oxiguitar-mobile`**, so the iPad app can join it. Cost: moving an estimated 2,000 lines of the desktop app into a shared core crate, and a second release when a change spans both.

**Application ID: `io.github.mateusrdp.oxiguitar`.** It can never change: another ID is another app, without the user's files or updates. It ties the name to your GitHub account for good. If you ever want a domain of your own there, it has to be before the first release.

**It is tied to a second choice.** Google now asks for apps to be registered by a verified developer, by ID and signing key; enforcement starts to go worldwide in January 2027. Its free account without an identity check (up to 50 devices) takes only IDs **never seen on Android before**. So decide between full registration (an identity check and 25 US dollars), the limited account and none **before the first public APK**. The full comparison comes with step 3; nothing has to be paid or registered now.

## The plan for the stage

Built on 26 Dec 2026; "The app, as built" has the particulars.

Four features, each a pull request of its own, before the editor. None needs a new permission or a change in the core.

**Where the buttons go.** The bar keeps seven icons: put away, open, tracks, screen, practice, scroll, play. "Screen" opens a second row, which can be put away as the practice row can: layout, dark page, keep the screen on, eInk.

**Keeping the screen on.** A switch, on at first, for as long as a song is shown and the app is in front. The list of recent files lets the screen turn off. It replaces today's rule, where only playing keeps the screen on. Turned off, playing and scrolling still keep it on.

**Scrolling by itself.**

- A button of its own that doubles as its pause. Scrolling and playing never run together: starting one stops the other at the same place.
- It runs the song's own timeline (tempo changes, repeats, loop and speed), which the core builds from the score alone. So no plugin, sound set or audio output is loaded, and it works on phones too old for the player.
- It never asks for audio focus: a backing track or a metronome in another app goes on.
- Its clock is the system's steady clock, read once for each frame drawn, and only while it runs. The count-in, when it is on, waits a bar in silence.
- The cursor and the turning of the page are the player's. The next line of music has to be on the screen before it is needed. A tap moves the place, and a finger can look elsewhere until the next line, as while playing.
- Leaving the app pauses it.

**Several tracks.**

- In the list of tracks, a tap on a name shows that track alone, and a tap on its mark adds it to the page or takes it away. One always stays.
- They are engraved together, as on the desktop, in the score's order. The cursor and the loop cover all of them.
- The choice is kept with the file, in the list of recent files. The place stays, as it is kept by bar.

**eInk.** One button with three states: off, colour, monochrome.

- Nothing moves by itself: no animation, no fling and no cursor gliding through the bar. A drag turns the page by a screenful, keeping one line of music from the last one. A pinch redraws once, when the fingers lift.
- While playing or scrolling, the line of music being played is marked, and the screen changes only when the line does. Between two lines the app sleeps until the next one is due: one wake-up for each line, never a repeated one.
- Monochrome draws everything in black on white, the marks and the app's bars too, and tells states apart by shape instead of colour. Grey is left only at the edges of letters and lines, where it keeps them sharp. Colour keeps the file's colours, with plain, strong ones for our own marks.
- The dark page still works, for those who want it.
- The user turns it on. The app doesn't guess the kind of screen from the maker's name, and uses no maker's library: how the panel refreshes stays in the tablet's own settings.

**Tests.** Each has window tests and a features row. The emulators check that the screen stays on past its time-out while nothing plays, and lets go when the switch is off; that scrolling opens no audio output and takes no focus from another app; and that in eInk mode an idle page and a scroll within a line take no processor time. Contrast and ghosting can only be judged on a real eInk tablet.

## Editing by touch

Approved by Mateus on 26 Dec 2026, for small changes. Built the same day; "The app, as built" has the particulars.

- **A pencil turns editing on**, so reading never changes a song. On a tablet the frets, the rhythm and the effects are all in sight at once, where a phone has a strip and a row to open. No editing while playing or scrolling.
- **Notes.** A tap puts the caret on a string and a beat. A strip of frets at the bottom, which scrolls and can be put away, enters a note with one press and plays it. The caret stays after a note, so a chord is a few presses.
- **Rhythm.** Icons for shorter, longer, dot, triplet, rest, tie, delete, undo and redo. Arrows move the caret, and add beats at the end.
- **Selection.** The loop's two ends to drag, with cut, copy and paste.
- **Effects.** A second row that can be put away: hammer-on and pull-off, slide, bend, palm mute. The rest stays on the desktop.
- **Saving.** Work is kept privately as it goes, and saved to a file through Android's picker. What the format can't hold is said before. When the original's format can't hold the song, the app offers `.gp`, and says what would still be lost.

## What comes next

**The first release.** What it needs is built ("The release, as built"). It waits for Mateus: the key, the application ID confirmed, and the button.

**Done when** the corpus files from Guitar Pro 5 on open on one device and the ones Mateus picks play correctly, and Obtainium installs the app and updates it to the next release. The corpus never goes into the repository, CI or an APK.

## What a phone still has to answer

Scrolling, start-up and underruns, and whether the caret and the strip are comfortable under a thumb. NAM's load can wait. `spikes/README.md` says how to try the APKs and what to send back.
