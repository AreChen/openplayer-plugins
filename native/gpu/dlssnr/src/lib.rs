include!("../../common.rs");
use std::sync::Arc;
mod nr;
use nr::{
    NeuralRenderingParameters, NeuralRenderingStyle, NrPreset, NrProcessor, VerifiedNrRuntime,
};

struct Filter {
    processor: NrProcessor,
    settings: Option<native::Settings>,
}
unsafe impl Provider for Filter {
    const STAGE: u32 = native::FILTER;
    type Error = anyhow::Error;
    fn status(error: &Self::Error) -> i32 {
        if error.is::<nr::NeuralRuntimeBusy>() {
            native::BUSY
        } else {
            native::ERROR
        }
    }
    unsafe fn create(c: &Call) -> Result<Self> {
        let runtime = VerifiedNrRuntime::open(&unsafe { directory(c) }?)?;
        unsafe {
            NrProcessor::new(
                Arc::new(runtime),
                borrow(&c.device)?,
                borrow(&c.queue)?,
                c.width,
                c.height,
                NrPreset::Standard,
            )
        }
        .map(|processor| Self {
            processor,
            settings: None,
        })
    }
    unsafe fn process(&mut self, c: &mut Call) -> Result<()> {
        match c.op {
            op::CONFIGURE => {
                ensure!(c.settings.count == 6, "Invalid NR parameters");
                self.settings = Some(c.settings);
                Ok(())
            }
            op::RESIZE => self.processor.resize(c.width, c.height),
            op::PROCESS => {
                let mut parameters = c.parameters;
                if let Some(options) = self.settings {
                    for (slot, value) in parameters.iter_mut().zip(options.values).take(6) {
                        *slot = value.min(255) as u8;
                    }
                    if c.parameters[7] != 0 {
                        parameters[0] = 0;
                    }
                }
                let [strength, detail, tone, skin_detail, mask, style, max_fps, _] = parameters;
                self.processor.set_parameters(NeuralRenderingParameters {
                    strength,
                    detail,
                    tone,
                    skin_detail,
                    skin_mask: mask != 0,
                    style: match style {
                        1 => NeuralRenderingStyle::Natural,
                        2 => NeuralRenderingStyle::Cinema,
                        _ => NeuralRenderingStyle::Standard,
                    },
                    max_fps,
                });
                let output = unsafe {
                    self.processor
                        .process(borrow(&c.list)?, borrow(&c.input)?, c.reset != 0)
                }?;
                c.output = output.into_raw();
                Ok(())
            }
            _ => anyhow::bail!("Unsupported filter operation"),
        }
    }
}
openplayer_plugin_sdk::export_video_provider!(Filter);
