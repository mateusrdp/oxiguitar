// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! `oxiguitar-cli tools`: list the tools: the core's (those `run` runs,
//! each with the JSON Schema of its options), then those the installed
//! plugins add.

use std::process::ExitCode;

pub(crate) fn list() -> ExitCode {
    for tool in oxiguitar_automation::entries() {
        println!("{:<24} {}", tool.id, tool.name);
        println!("{:<24} {}", "", tool.description);
        println!("{:<24} options: {}", "", tool.options);
    }
    for tool in crate::plugins::plugins().tools() {
        let id = format!(
            "{}/{}",
            tool.plugin.manifest.as_ref().map_or("", |m| m.id.as_str()),
            tool.spec.id
        );
        println!("{id:<24} {} ({})", tool.spec.name, tool.plugin.name());
        if !tool.spec.description.is_empty() {
            println!("{:<24} {}", "", tool.spec.description);
        }
    }
    ExitCode::SUCCESS
}
