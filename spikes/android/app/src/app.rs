// SPDX-License-Identifier: GPL-3.0-or-later

//! The window's side: what is in sight, the tiles it needs, the pinch, the
//! player's buttons and the report.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use oxiguitar_display::Rect;
use oxiguitar_host::{Core, Folders, Level, Plugins, SharedSettings};
use oxiguitar_layout::Hits;
use oxiguitar_model::Score;
use slint::{ComponentHandle, Image, Model, Rgba8Pixel, SharedPixelBuffer, VecModel};

use crate::canvas::{Sheets, TILE};
use crate::measure::{Frames, say, since_start, spread};
use crate::{cursor, sound, worker};

slint::include_modules!();

/// Logical pixels per point at 100 %: a phone is held closer than a screen,
/// so smaller than the desktop's 4/3.
const PX_PER_PT: f32 = 1.0;
/// The amp model the NAM button plays guitars and basses through, in the
/// `nam` folder.
const NAM_MODEL: &str = "wavenet_a1_standard.nam";

/// Where the program is, and what only its system can do.
pub struct Place {
    /// The app's own folder: `plugins`, `soundfonts` and `nam` in it.
    pub data: PathBuf,
    pub cache: PathBuf,
    /// The song to open.
    pub song: Vec<u8>,
    /// Lets the user pick a file, which comes back through [`picked`].
    pub pick: Box<dyn Fn()>,
}

/// Plugins' messages go to the log.
struct Log;

impl Core for Log {
    fn notify(&self, _: Level, text: String) {
        say("plugin", text);
    }
}

struct State {
    plugins: Plugins,
    /// The app's own folder.
    data: PathBuf,
    score: Arc<Score>,
    sheets: Sheets,
    hits: Hits,
    /// The engraving `sheets` is.
    made: u64,
    zoom: f32,
    /// Pixels per point the tiles are drawn at.
    scale: f32,
    /// The tiles there are, in the order of `shown`, which the window draws.
    tiles: Vec<(u32, u32)>,
    shown: Rc<VecModel<Tile>>,
    asked: BTreeSet<(u32, u32)>,
    /// How far down the page the view was when a new engraving was asked
    /// for, as a part of its height.
    keep: f32,
    width: f32,
    playing: Option<sound::Playing>,
    /// What the last song's sound was like.
    heard: String,
    nam: bool,
    frames: Frames,
    tile_ms: Vec<f32>,
    engrave_ms: f32,
    read_ms: f32,
    first_page_ms: Option<f64>,
    page: Sender<worker::Ask>,
    sound: Sender<sound::Ask>,
}

type Shared = Rc<RefCell<State>>;

thread_local! {
    /// The window's state, for what other threads tell it.
    static HERE: RefCell<Option<(Shared, slint::Weak<SpikeWindow>)>> = const { RefCell::new(None) };
}

/// Runs `f` on the window's thread with its state.
fn on_window(f: impl FnOnce(&Shared, &SpikeWindow) + Send + 'static) {
    // It fails only once the window's loop has ended, when nobody listens.
    let _ = slint::invoke_from_event_loop(move || {
        let here = HERE.with_borrow(|h| h.clone());
        if let Some((state, ui)) = here
            && let Some(ui) = ui.upgrade()
        {
            f(&state, &ui);
        }
    });
}

/// The user picked a file, now at this path in the app's cache: a SoundFont
/// becomes the sound set, anything else is opened as a song.
pub fn picked(file: Result<PathBuf, String>) {
    on_window(move |state, ui| {
        let text = match file.and_then(|path| take(state, ui, &path)) {
            Ok(text) | Err(text) => text,
        };
        say("picked", &text);
        ui.set_status(text.into());
    });
}

fn take(state: &Shared, ui: &SpikeWindow, path: &Path) -> Result<String, String> {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut head = [0u8; 12];
    let _ = std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head));
    if head.starts_with(b"RIFF") && head.ends_with(b"sfbk") {
        // The only set there, so the one the plugin finds.
        let folder = state.borrow().data.join("soundfonts");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder)
            .and_then(|()| std::fs::rename(path, folder.join(&name)))
            .map_err(|e| format!("{name} couldn't be kept: {e}"))?;
        return Ok(format!("Plays with {name}"));
    }
    let song = std::fs::read(path).map_err(|e| format!("{name}: {e}"))?;
    let score = read(&state.borrow().plugins, &song)?;
    open(state, ui, score);
    Ok(name)
}

/// Shows `score`.
fn open(state: &Shared, ui: &SpikeWindow, score: Score) {
    {
        let mut s = state.borrow_mut();
        let _ = s.sound.send(sound::Ask::Stop);
        s.score = Arc::new(score);
        s.width = 0.0;
        s.frames = Frames::default();
    }
    ui.set_view_y(0.0);
    engrave(state, ui);
}

fn repeat<T: Clone>(items: &[T], times: usize) -> Vec<T> {
    items
        .iter()
        .cycle()
        .take(items.len() * times)
        .cloned()
        .collect()
}

/// The song `times` times over: something long enough to scroll.
fn longer(score: &Score, times: usize) -> Score {
    let mut long = score.clone();
    long.master_bars = repeat(&score.master_bars, times);
    for (t, from) in long.tracks.iter_mut().zip(&score.tracks) {
        for (s, from) in t.staves.iter_mut().zip(&from.staves) {
            s.bars = repeat(&from.bars, times);
        }
    }
    long
}

/// The host over the plugins in the app's folder. It installs no crash
/// handler: on Android the system reports crashes itself.
///
/// One for the whole process: a plugin starts once per process, and Android
/// keeps the process when the user closes the app with Back, then runs this
/// again in it.
fn host(place: &Place) -> Plugins {
    static PLUGINS: OnceLock<Plugins> = OnceLock::new();
    PLUGINS.get_or_init(|| find_plugins(place)).clone()
}

fn find_plugins(place: &Place) -> Plugins {
    let folders = Folders {
        config: place.data.clone(),
        data: place.data.clone(),
        user_plugins: place.data.join("plugins"),
        cache: place.cache.clone(),
        system_plugins: Vec::new(),
        program_plugins: None,
    };
    let plugins = Plugins::discover(
        &folders.default_plugin_folders(),
        SharedSettings::default(),
        oxiguitar_host::NO_DISPLAY,
        Arc::new(Log),
    );
    for p in plugins.found() {
        say("found", format_args!("{} {:?}", p.name(), p.state));
    }
    let _ = folders.ensure_shared(&plugins.shared_folders());
    plugins.use_folders(folders);
    plugins
}

fn read(plugins: &Plugins, song: &[u8]) -> Result<Score, String> {
    let opened = plugins.open(song, Some("gp")).map_err(|e| e.to_string())?;
    let mut score = oxiguitar_model::wire::from_wire(opened.read.score)?;
    oxiguitar_edit::finger_pitched(&mut score);
    oxiguitar_edit::plain_spellings(&mut score);
    Ok(score)
}

/// Opens the song and runs the window until it closes.
pub fn run(place: Place) -> Result<(), Box<dyn std::error::Error>> {
    let plugins = host(&place);
    let start = Instant::now();
    let score = Arc::new(read(&plugins, &place.song)?);
    let read_ms = start.elapsed().as_secs_f32() * 1000.0;

    let ui = SpikeWindow::new()?;
    let state = Rc::new(RefCell::new(State {
        plugins: plugins.clone(),
        data: place.data.clone(),
        score,
        sheets: Sheets::default(),
        hits: Hits::default(),
        made: 0,
        zoom: 1.0,
        scale: 1.0,
        tiles: Vec::new(),
        shown: Rc::default(),
        asked: BTreeSet::new(),
        keep: 0.0,
        width: 0.0,
        playing: None,
        heard: String::new(),
        nam: false,
        frames: Frames::default(),
        tile_ms: Vec::new(),
        engrave_ms: 0.0,
        read_ms,
        first_page_ms: None,
        page: worker::start(|t| on_window(move |s, ui| page_told(s, ui, t))),
        sound: sound::start(plugins, |t| on_window(move |s, ui| sound_told(s, ui, t))),
    }));
    ui.set_tiles(state.borrow().shown.clone().into());
    HERE.set(Some((state.clone(), ui.as_weak())));

    ui.on_view_changed(with(&state, &ui, |s, ui| {
        s.borrow_mut().frames.moved();
        ask_tiles(s, ui);
    }));
    ui.on_resized(with(&state, &ui, engrave));
    let (s, w) = (state.clone(), ui.as_weak());
    ui.on_pinched(move |live| {
        let Some(ui) = w.upgrade() else { return };
        {
            let mut s = s.borrow_mut();
            s.zoom = (s.zoom * live).clamp(0.4, 4.0);
            s.width = 0.0;
            say("zoom", s.zoom);
        }
        engrave(&s, &ui);
    });
    ui.on_play(with(&state, &ui, |s, ui| {
        let s = s.borrow();
        let ask = if s.playing.is_some() {
            sound::Ask::Stop
        } else {
            ui.set_status("Getting the sounds ready…".into());
            sound::Ask::Play(with_nam(&s.score, s.nam))
        };
        let _ = s.sound.send(ask);
    }));
    ui.on_play_frame({
        let f = with(&state, &ui, play_frame);
        move |_| f()
    });
    let pick = place.pick;
    ui.on_pick(pick);
    ui.on_longer(with(&state, &ui, |s, ui| {
        let long = longer(&s.borrow().score, 50);
        open(s, ui, long);
    }));
    ui.on_toggle_nam(with(&state, &ui, |s, ui| {
        let on = !s.borrow().nam;
        s.borrow_mut().nam = on;
        ui.set_nam(on);
    }));
    ui.on_measure(with(&state, &ui, |s, ui| {
        let text = report(&s.borrow());
        let shown = ui.get_report().is_empty();
        ui.set_report(if shown { text.as_str() } else { "" }.into());
        for (i, line) in text.lines().enumerate() {
            say(&format!("report.{i}"), line);
        }
    }));
    let drawn = state.clone();
    let w = ui.as_weak();
    ui.window().set_rendering_notifier(move |when, _| {
        if matches!(when, slint::RenderingState::AfterRendering)
            && let Some(ui) = w.upgrade()
        {
            frame_drawn(&drawn, &ui);
        }
    })?;
    ui.run()?;
    HERE.set(None);
    Ok(())
}

/// A callback over the window and its state.
fn with(
    state: &Shared,
    ui: &SpikeWindow,
    f: impl Fn(&Shared, &SpikeWindow) + 'static,
) -> impl Fn() + 'static {
    let (state, ui) = (state.clone(), ui.as_weak());
    move || {
        if let Some(ui) = ui.upgrade() {
            f(&state, &ui);
        }
    }
}

/// Opens an output through its plugin, as the desktop app does, and says how
/// that went: cpal's AAudio host asks for Android's Java context, which only
/// a library that Android started has.
fn probe_output(plugins: &Plugins) {
    if plugins
        .declared_services(oxiguitar_host::api::audio_device::INTERFACE)
        .is_empty()
    {
        return;
    }
    let opened = plugins.open_stream(oxiguitar_play::engine::RATE, "", |out, _, _| out.fill(0.0));
    say(
        "output_plugin",
        match opened {
            Ok(s) => format!("opened {}", s.opened().device),
            Err(e) => format!("failed: {e}"),
        },
    );
}

/// The score with every guitar and bass through the amp model, or as it is.
fn with_nam(score: &Arc<Score>, on: bool) -> Arc<Score> {
    if !on {
        return score.clone();
    }
    let mut score = (**score).clone();
    for t in score
        .tracks
        .iter_mut()
        .filter(|t| t.instrument.is_fretted())
    {
        t.plugins.insert(
            "oxiguitar.nam".into(),
            format!(r#"{{"on":true,"model":"{NAM_MODEL}"}}"#),
        );
    }
    Arc::new(score)
}

/// Engraves again when the view's width or the zoom has changed.
fn engrave(state: &Shared, ui: &SpikeWindow) {
    let mut s = state.borrow_mut();
    let width = ui.get_view_width();
    if width <= 0.0 || width == s.width {
        return;
    }
    s.width = width;
    let height = ui.get_canvas_height() * ui.get_live();
    s.keep = if height > 0.0 {
        -ui.get_view_y() / height
    } else {
        0.0
    };
    s.scale = PX_PER_PT * s.zoom * ui.window().scale_factor();
    let _ = s.page.send(worker::Ask::Engrave {
        score: s.score.clone(),
        width: width / (PX_PER_PT * s.zoom),
    });
}

/// What is in sight, in points.
fn in_sight(s: &State, ui: &SpikeWindow) -> Rect {
    let px = PX_PER_PT * s.zoom * ui.get_live();
    Rect::new(
        -ui.get_view_x() / px,
        -ui.get_view_y() / px,
        ui.get_view_width() / px,
        ui.get_view_height() / px,
    )
}

/// Asks for the tiles in sight and just beyond that aren't there, and lets
/// go of those far away.
fn ask_tiles(state: &Shared, ui: &SpikeWindow) {
    let mut s = state.borrow_mut();
    let (near, far) = Sheets::around(in_sight(&s, ui));
    let scale = s.scale;
    // From the end, so that what is left keeps its place.
    for i in (0..s.tiles.len()).rev() {
        let (c, r) = s.tiles[i];
        if !Sheets::tile_rect(c, r, scale).intersects(&far) {
            s.tiles.remove(i);
            s.shown.remove(i);
        }
    }
    let missing: Vec<(u32, u32)> = s
        .sheets
        .tiles_for(near, scale)
        .into_iter()
        .filter(|t| !s.tiles.contains(t))
        .collect();
    let wanted: BTreeSet<_> = missing.iter().copied().collect();
    if !missing.is_empty() && wanted != s.asked {
        s.asked = wanted;
        let _ = s.page.send(worker::Ask::Tiles {
            made: s.made,
            scale,
            tiles: missing,
        });
    }
}

/// Shows one more tile. The rest keep their place in the list, and so their
/// pictures in the graphics memory.
fn show_tile(s: &mut State, ui: &SpikeWindow, at: (u32, u32), image: Image) {
    let size = TILE as f32 / ui.window().scale_factor();
    s.tiles.push(at);
    s.shown.push(Tile {
        x: at.0 as f32 * size,
        y: at.1 as f32 * size,
        size,
        image,
    });
}

fn page_told(state: &Shared, ui: &SpikeWindow, told: worker::Tell) {
    match told {
        worker::Tell::Engraved {
            made,
            sheets,
            hits,
            ms,
        } => {
            {
                let mut s = state.borrow_mut();
                let (w, h) = sheets.size();
                let px = PX_PER_PT * s.zoom;
                s.made = made;
                s.sheets = sheets;
                s.hits = hits;
                s.engrave_ms = ms;
                s.tiles.clear();
                s.shown.set_vec(Vec::new());
                s.asked.clear();
                ui.set_live(1.0);
                ui.set_canvas_width(w * px);
                ui.set_canvas_height(h * px);
            }
            let keep = state.borrow().keep;
            ui.set_view_x(0.0);
            ui.set_view_y(-keep * ui.get_canvas_height());
            ask_tiles(state, ui);
        }
        worker::Tell::Tile {
            made,
            scale,
            at,
            pixels,
            ms,
        } => {
            let mut s = state.borrow_mut();
            if made != s.made || scale != s.scale {
                return;
            }
            let pixels = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&pixels, TILE, TILE);
            show_tile(&mut s, ui, at, Image::from_rgba8_premultiplied(pixels));
            s.asked.remove(&at);
            s.tile_ms.push(ms);
        }
    }
}

fn frame_drawn(state: &Shared, ui: &SpikeWindow) {
    // A frame drawn while the state changes is the change's own.
    let Ok(mut s) = state.try_borrow_mut() else {
        return;
    };
    let finished = s.made > 0
        && s.sheets
            .tiles_for(in_sight(&s, ui), s.scale)
            .iter()
            .all(|t| s.tiles.contains(t));
    s.frames.drawn(finished);
    if finished && s.first_page_ms.is_none() {
        s.first_page_ms = since_start();
        say("first_page_ms", s.first_page_ms.unwrap_or(-1.0));
        let scale = ui.window().scale_factor();
        let names = ["play", "open", "nam", "longer", "report"];
        for (name, at) in names.iter().zip(ui.invoke_places().iter()) {
            let (x, y) = ((at.x + 30.0) * scale, (at.y + 15.0) * scale);
            say(&format!("button.{name}"), format_args!("{x:.0} {y:.0}"));
        }
        // Now, so as not to count in the start.
        let plugins = s.plugins.clone();
        std::thread::spawn(move || probe_output(&plugins));
    }
}

fn sound_told(state: &Shared, ui: &SpikeWindow, told: sound::Tell) {
    let mut s = state.borrow_mut();
    match told {
        sound::Tell::Playing(p) => {
            say("ready_ms", p.ready_ms);
            s.playing = Some(p);
            ui.set_status("Playing".into());
            ui.set_playing(true);
        }
        sound::Tell::Stopped => {
            if let Some(p) = s.playing.take() {
                s.heard = format!(
                    "{}; {:.0} ms to get ready{}",
                    p.audio.line(oxiguitar_play::engine::RATE),
                    p.ready_ms,
                    if s.nam { "; NAM on" } else { "" }
                );
                say("audio", &s.heard);
            }
            ui.set_playing(false);
            ui.set_cursor_shown(false);
            ui.set_status("Stopped".into());
        }
        sound::Tell::Failed(why) => {
            say("sound_failed", &why);
            ui.set_status(why.into());
        }
    }
}

/// One frame while the song plays: the cursor goes where the sound is.
fn play_frame(state: &Shared, ui: &SpikeWindow) {
    let s = state.borrow();
    let Some(p) = &s.playing else { return };
    let (heard, ended) = p.heard();
    if ended {
        let _ = s.sound.send(sound::Ask::Stop);
        return;
    }
    let Some((visit, offset)) = heard.and_then(|t| p.timeline.find(t.max(0.0))) else {
        return;
    };
    let v = &p.timeline.visits()[visit];
    let bar = v.visit.bar;
    let status = format!("Bar {}", bar + 1);
    if ui.get_status() != status.as_str() {
        ui.set_status(status.into());
    }
    let length = p.timeline.map.bar_length(bar).to_f64();
    if let Some(c) = cursor::at(&s.hits, &s.score, bar, offset, length) {
        let px = PX_PER_PT * s.zoom;
        ui.set_cursor_x(c.x * px);
        ui.set_cursor_y(c.top * px);
        ui.set_cursor_height((c.bottom - c.top) * px);
        ui.set_cursor_shown(true);
    }
}

fn report(s: &State) -> String {
    let heard = match &s.playing {
        Some(p) => p.audio.line(oxiguitar_play::engine::RATE),
        None if s.heard.is_empty() => "nothing played yet".into(),
        None => s.heard.clone(),
    };
    format!(
        "Start to first page: {:.0} ms (file read {:.0}, engraved {:.0})\nScrolling: {}; {} frames unfinished\nTiles: {}\nSound: {heard}",
        s.first_page_ms.unwrap_or(-1.0),
        s.read_ms,
        s.engrave_ms,
        spread(&s.frames.gaps),
        s.frames.unfinished,
        spread(&s.tile_ms),
    )
}
