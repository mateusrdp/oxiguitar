// SPDX-License-Identifier: GPL-3.0-or-later

//! Android's side: the entry point, the files that come in the APK, and the
//! two calls that cross to Java (`MainActivity.java`).

use std::ffi::{CStr, CString};
use std::io::Read;
use std::path::{Path, PathBuf};

use jni::objects::{JClass, JObject, JString};
use jni::sys::jint;
use jni::{EnvUnowned, JavaVM, jni_sig, jni_str};

#[cfg(feature = "femtovg")]
use android_activity::AndroidApp;
#[cfg(feature = "skia")]
use slint::android::AndroidApp;

use crate::app::{Place, picked, run};

/// Where Android starts the program, on a thread of its own.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    crate::measure::say("entered_ms", crate::measure::since_start().unwrap_or(-1.0));
    #[cfg(feature = "skia")]
    let started = slint::android::init(app.clone()).map_err(|e| e.to_string());
    #[cfg(feature = "femtovg")]
    let started = crate::backend::init(app.clone()).map_err(|e| e.to_string());
    let ran = started
        .and_then(|()| place(app))
        .and_then(|p| run(p).map_err(|e| e.to_string()));
    crate::measure::say("ended", format_args!("{ran:?}"));
}

/// The app's folders, with the APK's plugins and amp model copied into them.
fn place(app: AndroidApp) -> Result<Place, String> {
    let data = app
        .internal_data_path()
        .ok_or("Android gave no data folder")?;
    let cache = data.with_file_name("cache");
    for folder in [c"plugins", c"nam"] {
        copy_assets(&app, folder, &data)
            .map_err(|e| format!("{}: {e}", folder.to_string_lossy()))?;
    }
    let song = asset(&app, c"song.gp").ok_or("the APK has no song")?;
    Ok(Place {
        data,
        cache,
        song,
        pick: Box::new(move || pick(&app)),
    })
}

fn asset(app: &AndroidApp, name: &CStr) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    app.asset_manager()
        .open(name)?
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

/// Copies the APK's folder `name` into `data`, but for files already there at
/// the same size.
fn copy_assets(app: &AndroidApp, name: &CStr, data: &Path) -> std::io::Result<()> {
    let assets = app.asset_manager();
    let to = data.join(&*name.to_string_lossy());
    std::fs::create_dir_all(&to)?;
    for file in assets.open_dir(name).into_iter().flatten() {
        let path = CString::new([name.to_bytes(), b"/", file.to_bytes()].concat())?;
        let Some(mut from) = assets.open(&path) else {
            continue;
        };
        let to = to.join(&*file.to_string_lossy());
        if std::fs::metadata(&to).is_ok_and(|m| m.len() == from.length() as u64) {
            continue;
        }
        std::io::copy(&mut from, &mut std::fs::File::create(&to)?)?;
    }
    Ok(())
}

/// Shows the document picker; the file comes back through `picked`.
fn pick(app: &AndroidApp) {
    // SAFETY: android-activity gives the process's Java VM and a global
    // reference to the activity, both valid while the app runs.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let shown = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        // SAFETY: as above; the reference is only borrowed for the call.
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
        env.call_method(&activity, jni_str!("pick"), jni_sig!("()V"), &[])?;
        Ok(())
    });
    if let Err(e) = shown {
        picked(Err(format!("the document picker didn't open: {e}")));
    }
}

/// `MainActivity.covered`: what the system's bars and the cut-outs cover, in
/// pixels. Slint's own backend asks for it itself.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_mateusrdp_oxiguitar_spike_MainActivity_covered<'local>(
    _: EnvUnowned<'local>,
    _: JClass<'local>,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
) {
    #[cfg(feature = "femtovg")]
    crate::backend::covered([left, top, right, bottom]);
    #[cfg(feature = "skia")]
    let _ = (left, top, right, bottom);
}

/// `MainActivity.picked`: a copy of the file the user picked, or why not.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_mateusrdp_oxiguitar_spike_MainActivity_picked<'local>(
    mut env: EnvUnowned<'local>,
    _: JClass<'local>,
    path: JString<'local>,
    error: JString<'local>,
) {
    env.with_env(|_| -> jni::errors::Result<()> {
        picked(if path.is_null() {
            Err(error.to_string())
        } else {
            Ok(PathBuf::from(path.to_string()))
        });
        Ok(())
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>();
}
