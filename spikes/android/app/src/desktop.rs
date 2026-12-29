// SPDX-License-Identifier: GPL-3.0-or-later

//! The spike's window on a Linux desktop: `spike-desktop FOLDER SONG`, with
//! the plugins in FOLDER/plugins and a sound set in FOLDER/soundfonts.

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(folder), Some(song)) = (args.next(), args.next()) else {
        eprintln!("usage: spike-desktop FOLDER SONG");
        std::process::exit(2);
    };
    let song = std::fs::read(&song).expect("the song reads");
    let place = oxiguitar_spike::app::Place {
        data: folder.clone(),
        cache: folder.join("cache"),
        song,
        pick: Box::new(|| eprintln!("put a sound set in FOLDER/soundfonts")),
    };
    oxiguitar_spike::app::run(place).expect("the window runs");
}
