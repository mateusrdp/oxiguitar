// SPDX-License-Identifier: GPL-3.0-or-later

//! An Android backend for Slint without Skia: the window through EGL and
//! Slint's FemtoVG renderer, which is Rust over the system's OpenGL ES.
//!
//! It holds what a viewer needs: the window coming and going, its size, its
//! density and the space the system bars take, touches with every finger, and
//! drawing in step with the screen. Slint's own backend also has text input,
//! the clipboard, a mouse and the system's colours, which need its Java
//! helper; none of that is here.
//!
//! Frames: while something moves, the loop draws again at once and
//! `eglSwapBuffers` waits for the screen, so nothing is timed here. Otherwise
//! it sleeps until Android or another thread wakes it.

use std::cell::{Cell, RefCell};
use std::ffi::CStr;
use std::num::NonZeroU32;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use android_activity::input::{InputEvent, MotionAction, MotionEvent};
use android_activity::{AndroidApp, AndroidAppWaker, InputStatus, MainEvent, PollEvent};
use glutin::config::{ConfigSurfaceTypes, ConfigTemplateBuilder};
use glutin::context::{ContextApi, ContextAttributesBuilder, PossiblyCurrentContext, Version};
use glutin::display::{Display, DisplayApiPreference};
use glutin::prelude::*;
use glutin::surface::{Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface};
use i_slint_core::input::TouchPhase;
use i_slint_core::lengths::{LogicalPoint, PhysicalEdges};
use i_slint_core::platform::InternalEvent;
use i_slint_core::window::{WindowAdapterInternal, WindowInner};
use i_slint_renderer_femtovg::opengl::OpenGLInterface;
use i_slint_renderer_femtovg::{
    FemtoVGOpenGLRenderer, FemtoVGOpenGLRendererExt, FemtoVGRendererExt,
};
use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use slint::platform::{EventLoopProxy, Platform, Renderer, WindowAdapter, WindowEvent};
use slint::{EventLoopError, PhysicalSize, PlatformError, Window};

type Failure = Box<dyn std::error::Error + Send + Sync>;

/// What the system's bars and the cut-outs cover: left, top, right, bottom.
/// Upstream (android-activity 0.6): `content_rect` leaves them out since apps
/// draw edge to edge (Android 15), so the activity says it.
static COVERED: Mutex<[i32; 4]> = Mutex::new([0; 4]);

/// The activity says what is covered, on its own thread.
pub fn covered(edges: [i32; 4]) {
    *COVERED.lock().unwrap_or_else(PoisonError::into_inner) = edges;
    // Before the window's loop runs there is nobody to tell: it reads the
    // edges when the window comes.
    let _ = slint::invoke_from_event_loop(|| {
        WINDOW.with_borrow(|w| {
            if let Some(w) = w.upgrade() {
                // The size is re-read with the insets; a refused event means
                // the window is going away.
                let _ = w.measure();
            }
        });
    });
}

thread_local! {
    /// The window, for what comes to its thread through the loop.
    static WINDOW: RefCell<Weak<AndroidWindow>> = const { RefCell::new(Weak::new()) };
}

/// Makes this Slint's platform for the program.
pub fn init(app: AndroidApp) -> Result<(), slint::platform::SetPlatformError> {
    let window = Rc::new_cyclic(|this: &Weak<AndroidWindow>| AndroidWindow {
        window: Window::new(this.clone()),
        // Without a window yet: Android gives one later.
        renderer: FemtoVGOpenGLRenderer::new_suspended(),
        app: app.clone(),
        redraw: Cell::new(false),
        shown: Cell::new(false),
    });
    WINDOW.set(Rc::downgrade(&window));
    slint::platform::set_platform(Box::new(Android {
        waker: app.create_waker(),
        app,
        window,
        jobs: Arc::default(),
    }))
}

/// The window's OpenGL ES context and surface.
struct Gl {
    display: Display,
    context: PossiblyCurrentContext,
    surface: Surface<WindowSurface>,
    // The surface draws into it, so it has to outlive it.
    _window: ndk::native_window::NativeWindow,
}

impl Gl {
    fn new(window: ndk::native_window::NativeWindow) -> Result<Gl, Failure> {
        let size = |n: i32| NonZeroU32::new(n.max(1).unsigned_abs()).unwrap_or(NonZeroU32::MIN);
        let (width, height) = (size(window.width()), size(window.height()));
        let handle = RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window.ptr().cast()));
        let screen = RawDisplayHandle::Android(AndroidDisplayHandle::new());
        // SAFETY: the display handle has no pointer in it, and the window's
        // is valid while `window` is held, which `Gl` does.
        unsafe {
            let display = Display::new(screen, DisplayApiPreference::Egl)?;
            let template = ConfigTemplateBuilder::new()
                .with_alpha_size(8)
                .with_stencil_size(8)
                .with_surface_type(ConfigSurfaceTypes::WINDOW)
                .compatible_with_native_window(handle)
                .build();
            let config = display
                .find_configs(template)?
                .min_by_key(GlConfig::num_samples)
                .ok_or("no OpenGL ES configuration draws in this window")?;
            let version = ContextAttributesBuilder::new()
                .with_context_api(ContextApi::Gles(Some(Version::new(2, 0))))
                .build(Some(handle));
            let surface = display.create_window_surface(
                &config,
                &SurfaceAttributesBuilder::<WindowSurface>::new().build(handle, width, height),
            )?;
            let context = display
                .create_context(&config, &version)?
                .make_current(&surface)?;
            surface.set_swap_interval(&context, SwapInterval::Wait(NonZeroU32::MIN))?;
            Ok(Gl {
                display,
                context,
                surface,
                _window: window,
            })
        }
    }
}

// SAFETY: `get_proc_address` answers with what EGL does.
unsafe impl OpenGLInterface for Gl {
    fn ensure_current(&self) -> Result<(), Failure> {
        if !self.context.is_current() {
            self.context.make_current(&self.surface)?;
        }
        Ok(())
    }

    fn swap_buffers(&self) -> Result<(), Failure> {
        Ok(self.surface.swap_buffers(&self.context)?)
    }

    fn resize(&self, width: NonZeroU32, height: NonZeroU32) -> Result<(), Failure> {
        self.ensure_current()?;
        self.surface.resize(&self.context, width, height);
        Ok(())
    }

    fn get_proc_address(&self, name: &CStr) -> *const std::ffi::c_void {
        self.display.get_proc_address(name)
    }
}

struct AndroidWindow {
    window: Window,
    renderer: FemtoVGOpenGLRenderer,
    app: AndroidApp,
    redraw: Cell<bool>,
    /// Whether Android has given a window to draw in.
    shown: Cell<bool>,
}

impl WindowAdapter for AndroidWindow {
    fn window(&self) -> &Window {
        &self.window
    }

    fn size(&self) -> PhysicalSize {
        self.app
            .native_window()
            .map_or_else(PhysicalSize::default, |w| {
                PhysicalSize::new(
                    w.width().max(0).unsigned_abs(),
                    w.height().max(0).unsigned_abs(),
                )
            })
    }

    fn renderer(&self) -> &dyn Renderer {
        &self.renderer
    }

    fn request_redraw(&self) {
        self.redraw.set(true);
    }

    fn internal(&self, _: i_slint_core::InternalToken) -> Option<&dyn WindowAdapterInternal> {
        Some(self)
    }
}

impl WindowAdapterInternal for AndroidWindow {
    fn safe_area_inset(&self) -> PhysicalEdges {
        self.insets()
    }
}

impl AndroidWindow {
    /// What the system's bars and the cut-outs cover on each side.
    fn insets(&self) -> PhysicalEdges {
        let [left, top, right, bottom] = *COVERED.lock().unwrap_or_else(PoisonError::into_inner);
        PhysicalEdges::new(top, bottom, left, right)
    }

    /// The window's size, density or insets changed.
    fn measure(&self) -> Result<(), PlatformError> {
        let scale_factor = self
            .app
            .config()
            .density()
            .map_or(1.0, |dpi| dpi as f32 / 160.0);
        self.window
            .dispatch_event_with_result(WindowEvent::ScaleFactorChanged { scale_factor })?;
        self.window
            .dispatch_event_with_result(WindowEvent::Resized {
                size: self.size().to_logical(scale_factor),
            })?;
        WindowInner::from_pub(&self.window)
            .set_window_item_safe_area(self.insets().to_logical(scale_factor));
        self.redraw.set(true);
        Ok(())
    }

    fn event(&self, event: &MainEvent<'_>) -> Result<(), PlatformError> {
        match event {
            MainEvent::InitWindow { .. } => {
                if let Some(w) = self.app.native_window() {
                    self.renderer
                        .set_opengl_context(Gl::new(w).map_err(PlatformError::OtherError)?)?;
                    self.shown.set(true);
                    self.measure()?;
                }
            }
            // The window is gone once this returns, and with it the context.
            MainEvent::TerminateWindow { .. } => {
                self.shown.set(false);
                self.renderer.clear_graphics_context()?;
            }
            MainEvent::WindowResized { .. }
            | MainEvent::ContentRectChanged { .. }
            | MainEvent::ConfigChanged { .. } => self.measure()?,
            MainEvent::RedrawNeeded { .. } => self.redraw.set(true),
            MainEvent::GainedFocus => {
                self.window
                    .dispatch_event_with_result(WindowEvent::WindowActiveChanged(true))?;
            }
            MainEvent::LostFocus => {
                self.window
                    .dispatch_event_with_result(WindowEvent::WindowActiveChanged(false))?;
            }
            MainEvent::InputAvailable => self.touches()?,
            _ => {}
        }
        Ok(())
    }

    fn touches(&self) -> Result<(), PlatformError> {
        let mut events = self
            .app
            .input_events_iter()
            .map_err(|e| PlatformError::Other(e.to_string()))?;
        while events.next(|event| match event {
            InputEvent::MotionEvent(m) => {
                self.touch(m);
                InputStatus::Handled
            }
            // The Back button and the volume keys stay Android's.
            _ => InputStatus::Unhandled,
        }) {}
        Ok(())
    }

    fn touch(&self, m: &MotionEvent<'_>) {
        // A finger going down or up names itself; a move or a cancel is of
        // every finger there is.
        let (phase, one) = match m.action() {
            MotionAction::Down | MotionAction::PointerDown => (TouchPhase::Started, true),
            MotionAction::Up | MotionAction::PointerUp => (TouchPhase::Ended, true),
            MotionAction::Move => (TouchPhase::Moved, false),
            MotionAction::Cancel => (TouchPhase::Cancelled, false),
            _ => return,
        };
        let scale = self.window.scale_factor();
        for (i, p) in m.pointers().enumerate() {
            if one && i != m.pointer_index() {
                continue;
            }
            self.window
                .dispatch_event(WindowEvent::internal(InternalEvent::Touch {
                    id: p.pointer_id(),
                    position: LogicalPoint::new(p.x() / scale, p.y() / scale),
                    phase,
                    event_time: None,
                    history: Default::default(),
                }));
        }
    }
}

/// What another thread asks of the window's.
enum Job {
    Quit,
    Run(Box<dyn FnOnce() + Send>),
}

type Jobs = Arc<Mutex<Vec<Job>>>;

struct Android {
    app: AndroidApp,
    window: Rc<AndroidWindow>,
    jobs: Jobs,
    waker: AndroidAppWaker,
}

impl Platform for Android {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }

    fn run_event_loop(&self) -> Result<(), PlatformError> {
        let w = &self.window;
        loop {
            let moving = w.shown.get() && (w.redraw.get() || w.window.has_active_animations());
            let wait = if moving {
                Some(Duration::ZERO)
            } else {
                slint::platform::duration_until_next_timer_update()
            };
            let mut done = Ok(false);
            self.app.poll_events(wait, |event| {
                slint::platform::update_timers_and_animations();
                if let PollEvent::Main(e) = &event {
                    done = match e {
                        MainEvent::Destroy => Ok(true),
                        e => w.event(e).map(|()| false),
                    };
                }
            });
            let jobs =
                std::mem::take(&mut *self.jobs.lock().unwrap_or_else(PoisonError::into_inner));
            for job in jobs {
                match job {
                    Job::Quit => return Ok(()),
                    Job::Run(f) => f(),
                }
            }
            if done? {
                return Ok(());
            }
            if w.shown.get() && (w.redraw.take() || w.window.has_active_animations()) {
                w.renderer.render()?;
            }
        }
    }

    fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> {
        Some(Box::new(Proxy {
            jobs: self.jobs.clone(),
            waker: self.waker.clone(),
        }))
    }
}

struct Proxy {
    jobs: Jobs,
    waker: AndroidAppWaker,
}

impl Proxy {
    fn ask(&self, job: Job) {
        self.jobs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(job);
        self.waker.wake();
    }
}

impl EventLoopProxy for Proxy {
    fn quit_event_loop(&self) -> Result<(), EventLoopError> {
        self.ask(Job::Quit);
        Ok(())
    }

    fn invoke_from_event_loop(&self, f: Box<dyn FnOnce() + Send>) -> Result<(), EventLoopError> {
        self.ask(Job::Run(f));
        Ok(())
    }
}
