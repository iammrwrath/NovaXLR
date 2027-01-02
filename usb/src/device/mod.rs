use crate::device::base::AttachGoXLR;
use crate::device::base::FullGoXLRDevice;
use crate::device::base::GoXLRDevice;
use anyhow::Result;
use goxlr_types::{DriverInterface, VersionNumber};
use tokio::sync::mpsc::Sender;

pub mod base;

cfg_if::cfg_if! {
    if #[cfg(target_os = "windows")] {
        // Under Windows, support both the official GoXLR TUSBAudio driver and
        // modern WinUSB / libusb (for UAC2 + WinUSB setups without Thesycon).
        mod tusb;
        mod libusb;

        use std::sync::atomic::{AtomicBool, Ordering};

        static USING_LIBUSB: AtomicBool = AtomicBool::new(false);

        fn prefer_libusb() -> bool {
            std::env::var("NOVAXLR_USB_BACKEND")
                .map(|v| v.eq_ignore_ascii_case("libusb") || v.eq_ignore_ascii_case("winusb"))
                .unwrap_or(false)
        }

        pub fn get_version() -> (DriverInterface, Option<VersionNumber>) {
            if prefer_libusb()
                || USING_LIBUSB.load(Ordering::Relaxed)
                || !tusb::tusbaudio::is_driver_installed()
            {
                return libusb::device::get_interface_version();
            }
            let tusb_ver = tusb::device::get_interface_version();
            if tusb_ver.1.is_some() {
                tusb_ver
            } else {
                libusb::device::get_interface_version()
            }
        }

        pub fn find_devices() -> Vec<GoXLRDevice> {
            if prefer_libusb() || !tusb::tusbaudio::is_driver_installed() {
                USING_LIBUSB.store(true, Ordering::Relaxed);
                return libusb::device::find_devices();
            }
            let tusb_devices = tusb::device::find_devices();
            if !tusb_devices.is_empty() {
                USING_LIBUSB.store(false, Ordering::Relaxed);
                return tusb_devices;
            }
            let libusb_devices = libusb::device::find_devices();
            if !libusb_devices.is_empty() {
                USING_LIBUSB.store(true, Ordering::Relaxed);
            }
            libusb_devices
        }

        pub fn from_device(
            device: GoXLRDevice,
            disconnect_sender: Sender<String>,
            event_sender: Sender<String>,
            skip_pause: bool,
        ) -> Result<Box<dyn FullGoXLRDevice>> {
            if device.identifier.is_some() {
                tusb::device::TUSBAudioGoXLR::from_device(
                    device,
                    disconnect_sender,
                    event_sender,
                    skip_pause,
                )
            } else {
                libusb::device::GoXLRUSB::from_device(
                    device,
                    disconnect_sender,
                    event_sender,
                    skip_pause,
                )
            }
        }
    } else {
        // If we're using Linux / MacOS / etc, utilise libUSB for control.
        mod libusb;
        use crate::device::libusb::device;

        pub fn get_version() -> (DriverInterface, Option<VersionNumber>) {
            device::get_interface_version()
        }

        pub fn find_devices() -> Vec<GoXLRDevice> {
            device::find_devices()
        }

        pub fn from_device(
            device: GoXLRDevice,
            disconnect_sender: Sender<String>,
            event_sender: Sender<String>,
            skip_pause: bool,
        ) -> Result<Box<dyn FullGoXLRDevice>> {
            device::GoXLRUSB::from_device(device, disconnect_sender, event_sender, skip_pause)
        }
    }
}
