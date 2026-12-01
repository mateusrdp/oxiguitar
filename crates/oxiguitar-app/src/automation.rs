// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The core's tools as plugins see and run them (`HostRequest::Tools` and
//! `RunTool`): `oxiguitar_automation`'s tools, listed as tool entries. The
//! command line lists and runs the same ones (`oxiguitar-cli run`).

use oxiguitar_host::api::message::{CORE_TOOLS, ToolEntry};

pub(crate) use oxiguitar_automation::{Run as CoreRun, parse};

/// The core's tools, as `HostRequest::Tools` lists them.
pub(crate) fn entries() -> Vec<ToolEntry> {
    oxiguitar_automation::entries()
        .into_iter()
        .map(|e| ToolEntry {
            owner: CORE_TOOLS.to_owned(),
            id: e.id.to_owned(),
            name: e.name.to_owned(),
            description: e.description,
            edits: e.edits,
            options: Some(e.options.to_string()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_is_the_cores_with_a_schema() {
        let entries = entries();
        assert!(entries.len() >= 11);
        for e in &entries {
            assert_eq!(e.owner, CORE_TOOLS);
            let schema: serde_json::Value =
                serde_json::from_str(e.options.as_deref().unwrap()).unwrap();
            assert_eq!(schema["type"], "object", "{}", e.id);
        }
    }
}
