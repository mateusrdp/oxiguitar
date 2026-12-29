// SPDX-License-Identifier: GPL-3.0-or-later

//! AAudio as an ordinary audio-device plugin, the way the ALSA plugin is
//! written: the spike loads it from its file to see whether cpal's AAudio
//! host works in a library that Android didn't start itself.

#[cfg(target_os = "android")]
mod android {
    use oxiguitar_audio_cpal::CpalDevice;
    use oxiguitar_plugin::{Error, Host, Plugin, Service};

    /// The plugin.
    #[derive(Debug)]
    pub struct Audio(CpalDevice);

    impl Plugin for Audio {
        fn start(host: Host) -> Result<Audio, Error> {
            Ok(Audio(CpalDevice::new(host, cpal::HostId::AAudio, "AAudio")))
        }

        fn service(&self, interface: &str, id: &str) -> Option<&dyn Service> {
            (interface == "audio-device" && id == "aaudio").then_some(&self.0 as &dyn Service)
        }
    }

    oxiguitar_plugin::export_plugin!(Audio);
}
#[cfg(target_os = "android")]
pub use android::Audio;
