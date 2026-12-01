// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The `song` tool: the song's information, as the Song tab sets it
//! ([`Command::Info`]). Only the fields given change; an empty text
//! clears one.

use oxiguitar_edit::Command;
use oxiguitar_model::ScoreInfo;
use serde_json::{Map, Value, json};

use crate::Session;
use crate::opts::Opts;

/// The text fields, as the options name them.
const TEXTS: &[&str] = &[
    "title",
    "subtitle",
    "artist",
    "album",
    "words",
    "music",
    "copyright",
    "transcriber",
    "instructions",
];

pub(crate) fn schema() -> Value {
    let mut properties = Map::new();
    for key in TEXTS {
        properties.insert((*key).to_owned(), json!({"type": "string"}));
    }
    properties.insert(
        "notices".to_owned(),
        json!({"type": "array", "items": {"type": "string"}, "description": "Free notes, one a line"}),
    );
    json!({
        "type": "object",
        "description": "Only the fields given change; an empty text clears one.",
        "properties": properties,
        "minProperties": 1,
        "additionalProperties": false
    })
}

/// The fields to set.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Job {
    texts: Vec<(&'static str, String)>,
    notices: Option<Vec<String>>,
}

impl Job {
    pub(crate) fn parse(map: &Map<String, Value>) -> Result<Job, String> {
        let keys: Vec<&str> = TEXTS.iter().copied().chain(["notices"]).collect();
        let o = Opts::new(map, &keys)?;
        let mut texts = Vec::new();
        for key in TEXTS {
            if let Some(t) = o.text(key)? {
                texts.push((*key, t.to_owned()));
            }
        }
        let notices = match o.get("notices") {
            None => None,
            Some(Value::Array(lines)) => Some(
                lines
                    .iter()
                    .map(|l| l.as_str().map(str::to_owned).ok_or("each notice is text"))
                    .collect::<Result<_, _>>()?,
            ),
            Some(_) => return Err("\"notices\" is a list of lines".to_owned()),
        };
        if texts.is_empty() && notices.is_none() {
            return Err(format!(
                "song needs a field to set: {}, notices",
                TEXTS.join(", ")
            ));
        }
        Ok(Job { texts, notices })
    }

    pub(crate) fn run(&self, session: &mut Session) -> Result<String, String> {
        let mut info: ScoreInfo = session.score.info.clone();
        for (key, text) in &self.texts {
            let field = match *key {
                "title" => &mut info.title,
                "subtitle" => &mut info.subtitle,
                "artist" => &mut info.artist,
                "album" => &mut info.album,
                "words" => &mut info.words,
                "music" => &mut info.music,
                "copyright" => &mut info.copyright,
                "transcriber" => &mut info.transcriber,
                _ => &mut info.instructions,
            };
            field.clone_from(text);
        }
        if let Some(notices) = &self.notices {
            info.notices.clone_from(notices);
        }
        let caret = session.caret;
        session.apply(caret, None, Command::Info(Box::new(info)));
        Ok("Song Information".to_owned())
    }
}
