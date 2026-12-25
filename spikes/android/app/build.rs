// SPDX-License-Identifier: GPL-3.0-or-later

//! Compiles the window, in the style Android apps use.

fn main() {
    let config = slint_build::CompilerConfiguration::new().with_style("material".into());
    slint_build::compile_with_config("ui/spike.slint", config).expect("the window compiles");
}
