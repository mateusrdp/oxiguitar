// SPDX-License-Identifier: GPL-3.0-or-later

//! What takes time and draws nothing itself: engraving, and drawing tiles.
//! It sleeps until asked, and only the newest request of each kind counts.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

use oxiguitar_display::smufl::Metadata;
use oxiguitar_display::{FontSet, Theme};
use oxiguitar_layout::{Hits, Layout, Options, engrave};
use oxiguitar_model::Score;
use oxiguitar_render::Raster;

use crate::canvas::{Sheets, TILE};

pub enum Ask {
    /// Engrave the score in the Vertical layout, `width` points wide.
    Engrave { score: Arc<Score>, width: f32 },
    /// Draw tiles of engraving `made`, at `scale` pixels per point.
    Tiles {
        made: u64,
        scale: f32,
        tiles: Vec<(u32, u32)>,
    },
}

pub enum Tell {
    Engraved {
        made: u64,
        sheets: Sheets,
        hits: Hits,
        ms: f32,
    },
    /// A tile's pixels, premultiplied RGBA.
    Tile {
        made: u64,
        scale: f32,
        at: (u32, u32),
        pixels: Vec<u8>,
        ms: f32,
    },
}

/// Starts the thread; `tell` is called on it.
pub fn start(tell: impl Fn(Tell) + Send + 'static) -> Sender<Ask> {
    let (to, from) = channel();
    std::thread::Builder::new()
        .name("page".into())
        .spawn(move || run(&from, &tell))
        .expect("the system makes threads");
    to
}

fn run(from: &Receiver<Ask>, tell: &dyn Fn(Tell)) {
    let fonts = FontSet::bundled();
    let meta = Metadata::bravura().expect("the bundled font's metadata reads");
    let mut raster = Raster::new();
    let mut sheets = Sheets::default();
    let mut current = 0u64;
    let mut waiting: VecDeque<Ask> = VecDeque::new();
    loop {
        if waiting.is_empty() {
            match from.recv() {
                Ok(m) => waiting.push_back(m),
                Err(_) => return,
            }
        }
        waiting.extend(from.try_iter());
        let Some(ask) = waiting.pop_front() else {
            continue;
        };
        // A later request of the same kind, or a new page, replaces this one.
        let old = waiting.iter().any(|w| {
            matches!(w, Ask::Engrave { .. })
                || matches!((w, &ask), (Ask::Tiles { .. }, Ask::Tiles { .. }))
        });
        if old {
            continue;
        }
        match ask {
            Ask::Engrave { score, width } => {
                let start = Instant::now();
                let options = Options {
                    layout: Layout::Vertical,
                    screen_width: width,
                    margin: 10.0,
                    ..Options::default()
                };
                let engraved = engrave(&score, &fonts, &meta, &options);
                sheets = Sheets::stack(engraved.pages);
                current += 1;
                tell(Tell::Engraved {
                    made: current,
                    sheets: sheets.clone(),
                    hits: engraved.hits,
                    ms: start.elapsed().as_secs_f32() * 1000.0,
                });
            }
            Ask::Tiles { made, scale, tiles } => {
                for at in tiles {
                    if made != current || !waiting.is_empty() {
                        break;
                    }
                    let start = Instant::now();
                    if let Some(px) =
                        sheets.draw_tile(&mut raster, &fonts, &Theme::LIGHT, at.0, at.1, scale)
                    {
                        debug_assert_eq!(px.width(), TILE);
                        tell(Tell::Tile {
                            made,
                            scale,
                            at,
                            pixels: px.take(),
                            ms: start.elapsed().as_secs_f32() * 1000.0,
                        });
                    }
                    waiting.extend(from.try_iter());
                }
            }
        }
    }
}
