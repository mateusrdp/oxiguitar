# Installing on macOS

OxiGuitar runs on Intel and Apple silicon. Install it with Homebrew, or open the .dmg and drag OxiGuitar to Applications. [Installing](installing.md) lists the files and the first-launch steps.

## Homebrew

With [Homebrew](https://brew.sh) installed, in Terminal:

```sh
brew tap mateusrdp/oxiguitar https://github.com/mateusrdp/oxiguitar-homebrew
brew trust mateusrdp/oxiguitar
brew install --cask oxiguitar
```

This installs OxiGuitar with the Guitar Pro, MIDI and Core Audio plugins, enough to open a file and play it. Other plugins install by name, for example `brew install --cask oxiguitar-nam`; the [tap's page](https://github.com/mateusrdp/oxiguitar-homebrew) lists them all. `brew upgrade` updates everything.

The second line is needed because Homebrew loads nothing from a tap other than its own until you trust it.

Homebrew no longer supports Intel Macs. On one of those, use the .dmg and the plugins' .pkg installers.

## Where plugins go

Plugins are files ending in `.oxp`. OxiGuitar looks for them in your own folder, `~/Library/Application Support/OxiGuitar/plugins`, and inside the app, in `Contents/PlugIns` (empty: the app holds no plugin). **Help → About** lists every folder it searches, and **Tools → Plugins…** every plugin it found.

## Plugins without Homebrew

The app holds the program only. Each plugin has an installer (.pkg) on its releases page. It installs for you alone, in your own Library, without asking for a password.

You need at least a plugin that reads Guitar Pro files, one that plays a score and the Core Audio plugin, which sends the sound to your speakers. This work depends on the [packages manual](https://mateusrdp.github.io/oxiguitar-packages/manual/plugins.html), which links to the manual and releases page of every plugin.

### Why macOS asks about OxiGuitar

OxiGuitar is signed without an Apple developer account (the project doesn't pay Apple for one), so macOS shows its warning the first time. See [Installing](installing.md) for **Open Anyway** in System Settings. A plugin that came in a download and is refused is cleared the same way: in Terminal,

```sh
xattr -d com.apple.quarantine ~/Library/Application\ Support/OxiGuitar/plugins/*.oxp
```

A plugin installed by a .pkg or by Homebrew isn't marked this way, so it needs no clearing.

If a plugin is missing, OxiGuitar says so once when it starts and links here.
