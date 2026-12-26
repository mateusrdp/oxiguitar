# OxiGuitar for Android on F-Droid: what it would take

An assessment, as Mateus asked on 25 Dec 2026. Nothing here is built or planned. F-Droid's rules are those on its site on 26 Dec 2026.

**In short:** nothing in the app or its licence stands in the way. Three things do for now: the app is too young, F-Droid's servers can't build it yet without two small changes to our build, and somebody has to decide first whose signature its users get. The third can't be changed later without everyone installing again.

## What F-Droid asks, and where we are

[F-Droid's inclusion policy](https://f-droid.org/en/docs/Inclusion_Policy/) and what we found:

| It asks | Today |
| --- | --- |
| Free licences for all of it | Yes. The app is GPL-3.0-or-later, `cargo deny` checks every crate, and TimGM6mb is GPL-2.0-only, a data file of its own |
| No proprietary library, no tracking, no ads | Yes. No library or service of Google's, and CI checks that |
| No [anti-feature](https://f-droid.org/en/docs/Anti-Features/) to label | None that we know of. The app has no internet permission and downloads nothing |
| No binaries in the source | Yes. F-Droid's own scanner (fdroidserver 2.4.6) finds 0 problems in oxiguitar-mobile |
| Built from source with free tools | Allowed: the Android SDK's prebuilt tools, rustup's Rust, crates and our own git tags. No Skia, which was one reason for our own renderer |
| An ID of its own | `io.github.mateusrdp.oxiguitar` |
| Developed in public for 6 months, or known to have users | **Not yet.** oxiguitar-mobile is public since 25 Dec 2026, so the end of June 2027 |
| Active, useful, more than a demo | Yes, for its reviewers to judge |

Its pages say nothing about code written with an AI assistant, which ours is. Its reviewers use their own judgement, so the request should say so openly.

## What we would have to change

All of it in `oxiguitar-mobile`, none in the core:

1. **An APK without a signature.** `build-apk.sh` always signs, with the debug key. F-Droid signs or compares by itself, so the script needs a way to stop before that. A few lines.
2. **The tools by version.** The script takes the newest build tools, platform and NDK it finds. F-Droid's server has many, so the versions of `get-android-tools.sh` have to be named, for our own CI too.
3. **Android's number in a file.** F-Droid finds a new version by reading its name and Android's number from the tag or a file. We work the number out from the version (`version_code.py`), and F-Droid's patterns can't do sums. A one-line file, written when the version changes, would do. The Release button's `bump.sh` doesn't know such a file, so the repository would need a `bump.sh` of its own.
4. **A description** in the folders F-Droid reads (`fastlane/metadata/android/en-US`): a title, a short and a long text, the icon, screenshots, and a changelog for each number.
5. **The recipe**, a file in F-Droid's own repository (`fdroiddata`), sent as a merge request on GitLab. It would call `build-apk.sh`: we have no Gradle, and a recipe may name its own commands.

An estimate: one or two sessions, then the review, which takes weeks and is out of our hands.

## Whose signature

Android updates an app only with the same signature. There are two ways:

| | F-Droid's key | Our key |
| --- | --- | --- |
| How | F-Droid builds and signs | F-Droid builds, compares its APK with ours byte for byte, and publishes ours |
| Someone with our APK who moves to F-Droid | Has to remove the app, and with it the songs and the work in it | Just goes on |
| A release that doesn't compare | Can't happen | Isn't published there until it does |
| Needs | Nothing more | A build that gives the same bytes anywhere |

**Ours is the better one, and it has to be ours from the first version there.**

**How far the build is from that.** The same source built twice on one machine, in two folders, gave the same bytes for everything but the app's own library, which contains the path of the folder. The seven plugins, the Java code and the resources were identical. Between that machine and GitHub's, with other versions of the NDK and the build tools, all the code differed. So it takes the versions of point 2, the same Rust, and paths that don't get into the library (`--remap-path-prefix`), then a CI job that builds twice and compares. That job is worth having without F-Droid too: anyone could then check that a release comes from its source.

## Google's registration of developers

From 2027 Android asks the same of apps from F-Droid as of ours: on certified devices a developer registered with Google, or the user's one-time permission. F-Droid [fights this](https://keepandroidopen.org/). Being there wouldn't spare our users the steps in the manual.

## Other ways to F-Droid's users

| | What it is | For us |
| --- | --- | --- |
| **A repository of our own** | Files that F-Droid's app reads, made by `fdroid update` from our signed APKs. It could be on oxiguitar-packages' site, beside apt and dnf. Users add its address once | Needs nobody's approval and no change to the build. Its index needs a key of its own, in the Site workflow |
| **IzzyOnDroid** | A well-known repository of developers' own APKs, taken from GitHub releases | **Not possible:** its [policy](https://izzyondroid.org/docs/general/AppInclusionPolicy/) wants code without a language model's output. Its limit of 30 MB would have been enough, as our APK has 26 |
| **Obtainium** | Reads our releases | What we do now |

## Recommendation

1. Now: Obtainium only.
2. If users ask for F-Droid before the summer: a repository of our own.
3. From July 2027: pin the tools and make the build reproducible, then ask F-Droid for inclusion with our own signature.
