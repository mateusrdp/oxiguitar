// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! `run`: one of the core's automation tools on a file, as a plugin runs
//! it in the app (`oxiguitar_automation`): with options in JSON, from the
//! start of the first track, written to a new file as `convert` writes.

use std::process::ExitCode;

use oxiguitar_automation::{At, Run};

use crate::plugins::open;

/// `run <in> <out> <tool> [<options>]`.
pub(crate) fn run(args: &[String]) -> ExitCode {
    let (input, output, tool, options) = match args {
        [i, o, t] => (i, o, t, None),
        [i, o, t, json] => (i, o, t, Some(json.as_str())),
        _ => {
            return crate::usage_error(
                "run takes a file to read, a file to write, a tool and its options (JSON)",
            );
        }
    };
    let tool = tool
        .strip_prefix(oxiguitar_host::api::message::CORE_TOOLS)
        .and_then(|t| t.strip_prefix('/'))
        .unwrap_or(tool);
    let job = match oxiguitar_automation::parse(tool, options) {
        Ok(Run::Job(job)) => job,
        Ok(other) => match other.job() {
            Some(job) => job,
            None => {
                eprintln!(
                    "oxiguitar-cli: {} runs only in the app, from its menu",
                    other.name()
                );
                return ExitCode::FAILURE;
            }
        },
        Err(why) => {
            eprintln!("oxiguitar-cli: {tool}: {why}");
            return ExitCode::FAILURE;
        }
    };
    let data = match std::fs::read(input) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("oxiguitar-cli: {input}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let opened = match open(input, &data) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("oxiguitar-cli: {input}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(at) = At::start(&opened.score) else {
        eprintln!("oxiguitar-cli: {input}: the score has no tracks or no bars");
        return ExitCode::FAILURE;
    };
    let done = match job.run(&opened.score, at) {
        Ok(done) => done,
        Err(why) => {
            eprintln!("oxiguitar-cli: {tool}: {why}");
            return ExitCode::FAILURE;
        }
    };
    println!("{}", done.report);
    let score = done.score.as_ref().unwrap_or(&opened.score);
    crate::convert::write(input, &opened.format, score, output)
}
