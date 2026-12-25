// SPDX-License-Identifier: GPL-3.0-or-later

//! The released nam plugin as a library for the target being built: its
//! `oxp` feature exports the entry symbol and the manifest section, and this
//! crate only gives it the `cdylib` crate type, which a dependency can't have.

extern crate oxiguitar_nam_plugin;
