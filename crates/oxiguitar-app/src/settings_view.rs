// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The Settings dialog's score text (#367): the rows the Viewer tab shows,
//! and its changes, kept in settings.json and engraved at once. The styles
//! themselves are `page_text.rs`'s; the faces are found on the worker.

use super::*;
use crate::page_text::{self, Change, PageTextPrefs};
use crate::ui::PageTextRow;
use oxiguitar_layout::{Align, PageField};

/// The styles from settings.json, at start.
pub(crate) fn init(app: &Shared, ui: &AppWindow) {
    {
        let mut s = app.borrow_mut();
        let stored = s.stored.get(page_text::KEY);
        s.settings.page_text = PageTextPrefs::from_value(stored.as_ref());
    }
    show(app, ui);
    let a = app.clone();
    ui.on_settings_opened(move || {
        // Listed once: fonts installed while the app runs show after a
        // restart, as in most programs.
        let s = a.borrow();
        if s.font_families.is_empty() {
            s.worker.send(Request::FontFamilies);
        }
    });
    let a = app.clone();
    ui.on_page_text_changed(move |row, what, value| {
        let Some(field) = field_at(row) else {
            return;
        };
        let on = value != 0;
        let index = usize::try_from(value).unwrap_or(0);
        let change = match what.as_str() {
            "shown" => Change::Shown(on),
            "size" => Change::Size(value),
            "bold" => Change::Bold(on),
            "italic" => Change::Italic(on),
            "underline" => Change::Underline(on),
            "align" => Change::Align(index),
            "colour" => Change::Colour(index),
            _ => return,
        };
        let changed = a.borrow_mut().settings.page_text.change(field, change);
        if changed {
            applied(&a);
        }
    });
    let a = app.clone();
    ui.on_page_family_picked(move |row, family| {
        let Some(field) = field_at(row) else {
            return;
        };
        let changed = a
            .borrow_mut()
            .settings
            .page_text
            .set_family(field, family.as_str());
        if changed {
            applied(&a);
        }
    });
}

/// The worker listed the installed font families.
pub(crate) fn families(app: &Shared, families: Vec<String>) {
    app.borrow_mut().font_families = families;
    let Some(ui) = app.borrow().ui.upgrade() else {
        return;
    };
    show(app, &ui);
}

fn field_at(row: i32) -> Option<PageField> {
    usize::try_from(row)
        .ok()
        .and_then(|i| PageField::ALL.get(i).copied())
}

/// A style changed: kept, shown and engraved.
fn applied(app: &Shared) {
    {
        let mut s = app.borrow_mut();
        let value = s
            .settings
            .page_text
            .to_value(s.stored.get(page_text::KEY).as_ref());
        if let Err(e) = s.stored.set(page_text::KEY, value) {
            s.footer.push(Level::Error, e);
            drop(s);
            sync_footer(app);
        }
    }
    let ui = app.borrow().ui.upgrade();
    if let Some(ui) = ui {
        show(app, &ui);
    }
    settings_changed(app);
}

/// The dialog's families and rows, from the styles.
fn show(app: &Shared, ui: &AppWindow) {
    let s = app.borrow();
    let prefs = &s.settings.page_text;
    let families = page_text::families(prefs, &s.font_families);
    let rows: Vec<PageTextRow> = prefs
        .iter()
        .map(|(field, style)| PageTextRow {
            label: field.label().into(),
            shown: style.shown,
            family: families
                .iter()
                .position(|f| *f == style.family)
                .map_or(-1, |i| i as i32),
            size: style.size.round() as i32,
            bold: style.bold,
            italic: style.italic,
            underline: style.underline,
            align: Align::ALL
                .iter()
                .position(|a| *a == style.align)
                .unwrap_or(0) as i32,
            colour: style.swatch(),
        })
        .collect();
    let names: Vec<SharedString> = families.iter().map(SharedString::from).collect();
    ui.set_font_families(ModelRc::new(VecModel::from(names)));
    ui.set_page_text_rows(ModelRc::new(VecModel::from(rows)));
}
