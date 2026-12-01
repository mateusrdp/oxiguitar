// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! `oxiguitar-cli`: inspect, convert and test score files without a window.
//! Files are read by the format plugins installed for the app.

mod convert;
mod events;
mod export;
mod info;
mod play;
mod plugins;
mod render;
mod run;
mod specimen;
mod tools;

use std::process::ExitCode;

const USAGE: &str = "\
Usage: oxiguitar-cli <command> [options]

Commands:
  info [--bars] <file>...    Print the structure of each file: format, header,
                             bars, tracks and the import log. --bars adds a
                             line per bar and track.
  detect <file>...           Print the format of each file and the plugin
                             that reads it, recognised from its contents
                             rather than its extension
  convert <file> <new file>  Read a file and write it in the format the new
                             file's extension names, through the format
                             plugins; prints what the new file can't hold
                             (its losses) and the plugins' notes
  render <file> [--png PREFIX] [--pdf FILE] [--scale N] [--dark]
         [--layout page|vertical|horizontal|parchment] [--width PT]
         [--paper a4|letter] [--tracks 1,2|all] [--staff-space PT]
         [--notation 2=tab,3=both] [--no-dynamics] [--tool ID]...
         [--quiet]
                             Engrave a score: PNG pages PREFIX-1.png, … (N
                             pixels per point, default 2) and/or a PDF.
                             --layout picks the staff layout (default page;
                             long sheets are cut into PNGs of at most 8192
                             pixels); --width is the window width for the
                             vertical layout; the PDF is always in pages;
                             --tracks picks tracks (default: the first);
                             --notation sets tracks' notation: std, tab or
                             both (default: tab for fretted instruments);
                             --no-dynamics hides dynamics markings;
                             --tool runs a tool on the score first, as the
                             app's Tools menu does; --quiet only reports
                             errors
  events <file>              Print the score as it plays: the bars in playing
                             order with their times in seconds, every note
                             (start, end, string, pitch, velocity, effects)
                             and the metronome's clicks
  play <file> [--from BAR] [--loop FIRST-LAST] [--speed PERCENT]
       [--count-in] [--metronome] [--tracks 1,3] [--device NAME | --wav FILE]
                             Play a score through the installed instrument
                             and audio-device plugins, printing each bar
                             as it is heard: from a bar, looping bars, at
                             25 to 200 % speed (the pitch stays), after a
                             bar of count-in, with the metronome, only some
                             tracks, on an output other than the
                             system's default, or into a WAV file.
                             Ctrl + C stops it
  export <file> <new file> [--bars FIRST-LAST] [--speed PERCENT] [--metronome]
                             Export the score's sound, as File → Export
                             does, through the installed exporter plugin
                             whose extension the new file has (.wav): the
                             whole song or some bars, at 25 to 200 %
                             speed, with the metronome, every track with
                             its sound, amp and mixer settings
  tools                      List the tools: the app's Tools menu, the
                             core's automation tools with their options
                             (JSON Schema), and the plugins'
  run <file> <new file> <tool> [<options>]
                             Run one of the core's automation tools (as
                             `tools` lists them) on the score with its
                             options in JSON, from the start of the first
                             track, and write the result as convert does:
                             run song.gp out.gp palette
                             '{\"item\": \"palm-mute\", \"where\":
                             {\"track\": \"Rhythm\", \"strings\": [6]}}'
  specimen [--png FILE] [--pdf FILE] [--scale N] [--dark]
                             Draw the render spike's test page into a PNG
                             (N pixels per point, default 2) and/or a PDF
  version                    Print the version and exit
  help                       Print this help

Files are read and written by the format plugins in the app's plugin folders
(or those settings.json lists); nothing is created or changed there.

Exit status: 0 if every file was read (and written), 1 if any could not be,
2 on bad usage.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("info") => info::run(rest),
        Some("detect") => info::detect(rest),
        Some("convert") => convert::run(rest),
        Some("render") => render::run(rest),
        Some("specimen") => specimen::run(rest),
        Some("events") => events::run(rest),
        Some("play") => play::run(rest),
        Some("export") => export::run(rest),
        Some("tools") => tools::list(),
        Some("run") => run::run(rest),
        Some("version" | "--version" | "-V") => {
            println!("oxiguitar-cli {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("help" | "--help" | "-h") | None => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => usage_error(&format!("unknown command '{other}'")),
    }
}

pub(crate) fn usage_error(msg: &str) -> ExitCode {
    eprintln!("oxiguitar-cli: {msg}\n\n{USAGE}");
    ExitCode::from(2)
}
