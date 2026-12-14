//! Minimal zero-copy filter. The returned texture carries a separate COM reference.
use openplayer_plugin_sdk::native::{self, Call, Provider, op};
use windows::{Win32::Graphics::Direct3D12::ID3D12Resource, core::Interface};
struct Passthrough;
unsafe impl Provider for Passthrough {
    const STAGE: u32 = native::FILTER;
    type Error = &'static str;
    unsafe fn create(_: &Call) -> Result<Self, Self::Error> {
        Ok(Self)
    }
    unsafe fn process(&mut self, c: &mut Call) -> Result<(), Self::Error> {
        match c.op {
            op::RESIZE => Ok(()),
            op::PROCESS => {
                let input =
                    unsafe { ID3D12Resource::from_raw_borrowed(&c.input) }.ok_or("No input")?;
                c.output = input.clone().into_raw();
                Ok(())
            }
            _ => Err("Unsupported operation"),
        }
    }
}
openplayer_plugin_sdk::export_video_provider!(Passthrough);
