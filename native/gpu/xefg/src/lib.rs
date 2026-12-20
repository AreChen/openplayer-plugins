include!("../../common.rs");
use openplayer_plugin_sdk::FrameGenerationFactor;
mod abi;
mod runtime;
use abi::{Engine, Marker, ResourceKind};
struct PresentStatus {
    frames_presented: u32,
    frame_generation_result: i32,
    generation_enabled: bool,
}
unsafe impl Provider for Engine {
    type Error = anyhow::Error;
    const STAGE: u32 = native::INTERPOLATOR;
    const FACTORS: u32 = (1 << 2) | (1 << 4) | (1 << 6);
    unsafe fn create(c: &Call) -> Result<Self> {
        let runtime = runtime::VerifiedXeFg::open(&unsafe { directory(c) }?)?;
        unsafe { Self::new(&runtime.directory, borrow(&c.device)?) }
    }
    unsafe fn process(&mut self, c: &mut Call) -> Result<()> {
        let factor =
            || FrameGenerationFactor::from_multiplier(c.value).context("Unsupported multiplier");
        match c.op {
            op::WRAP_SWAP_CHAIN => {
                c.output =
                    unsafe { self.swap_chain(borrow(&c.queue)?, borrow(&c.input)?, factor()?) }?
                        .into_raw();
                Ok(())
            }
            op::MULTIPLIER => self.set_multiplier(factor()?),
            op::ENABLE => self.set_enabled(c.enabled != 0),
            op::CONFIGURE => {
                ensure!(c.settings.count == 1, "Expected pacing setting");
                self.pace = c.settings.values[0] != 0;
                Ok(())
            }
            op::PACE if !self.pace => Ok(()),
            op::PACE => self.sleep(c.frame),
            op::MARKER => self.marker(
                c.frame,
                match c.value {
                    0 => Marker::SimulationStart,
                    1 => Marker::SimulationEnd,
                    2 => Marker::RenderSubmitStart,
                    3 => Marker::RenderSubmitEnd,
                    4 => Marker::PresentStart,
                    5 => Marker::PresentEnd,
                    _ => anyhow::bail!("Unknown latency marker"),
                },
            ),
            op::TAG_RESOURCE => unsafe {
                self.tag_resource(
                    borrow(&c.list)?,
                    c.frame,
                    match c.value {
                        1 => ResourceKind::Depth,
                        2 => ResourceKind::MotionVector,
                        _ => anyhow::bail!("Unknown guide"),
                    },
                    borrow(&c.input)?,
                    [c.width, c.height],
                )
            },
            op::TAG_FRAME => self.tag_frame(c.frame, c.frame_ms, c.reset != 0),
            op::PRESENT_ID => self.set_present_id(c.frame),
            op::STATUS => {
                let s = self.present_status();
                c.value = s.frames_presented;
                c.result = s.frame_generation_result;
                c.enabled = s.generation_enabled as u32;
                Ok(())
            }
            _ => anyhow::bail!("Unsupported interpolation operation"),
        }
    }
}
openplayer_plugin_sdk::export_video_provider!(Engine);
