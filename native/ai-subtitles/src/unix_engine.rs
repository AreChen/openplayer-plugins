//! One model per approved service process. No external CLI or shell on Unix.
use super::{Cue, Request, dialogue, option};
use anyhow::{Result, ensure};
use std::path::{Path, PathBuf};
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
    get_lang_str,
};

pub struct Engine {
    state: WhisperState,
    model: PathBuf,
    device: String,
}

impl Engine {
    pub fn open(exe: &Path, model: &Path, device: &str) -> Result<Option<Self>> {
        ensure!(
            exe == Path::new("builtin"),
            "Expected built-in recognition engine"
        );
        ensure!(
            device == "cpu"
                || (cfg!(target_os = "macos") && device == "metal")
                || (cfg!(all(target_os = "linux", feature = "cuda")) && device == "cuda"),
            "Unsupported speech device"
        );
        let mut settings = WhisperContextParameters::default();
        settings.use_gpu(device != "cpu");
        let context = WhisperContext::new_with_params(model, settings)?;
        Ok(Some(Self {
            state: context.create_state()?,
            model: model.into(),
            device: device.into(),
        }))
    }

    pub fn run(
        &mut self,
        req: &Request,
        pcm: &[u8],
        offset: u64,
        bounds: std::ops::Range<u64>,
        emit: &mut dyn FnMut(Cue) -> std::io::Result<()>,
    ) -> Result<(Vec<Cue>, Option<String>)> {
        ensure!(
            option(req, "whisper")? == "builtin"
                && Path::new(option(req, "weights")?) == self.model
                && option(req, "device")? == self.device,
            "Restart recognition after changing device or model"
        );
        let samples: Vec<_> = pcm
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| i16::from_le_bytes(*pair) as f32 / 32768.)
            .collect();
        let lang = option(req, "language")?;
        ensure!(
            lang == "auto" || whisper_rs::get_lang_id(lang).is_some(),
            "Invalid audio language"
        );
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(
            std::thread::available_parallelism().map_or(1, |n| n.get().min(4)) as i32,
        );
        params.set_language(Some(lang));
        params.set_no_context(true);
        params.set_token_timestamps(true);
        params.set_max_len(88);
        params.set_split_on_word(true);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        self.state.full(params, &samples)?;
        let ms = |t: i64| offset.saturating_add((t.max(0) as u64).saturating_mul(10));
        let mut cues = vec![];
        for segment in self.state.as_iter() {
            let text = segment.to_str_lossy()?;
            let start_ms = ms(segment.start_timestamp()).max(bounds.start);
            let end_ms = ms(segment.end_timestamp()).min(bounds.end);
            if start_ms < end_ms && dialogue(text.trim()) {
                let cue = Cue {
                    start_ms,
                    end_ms,
                    text: text.trim().into(),
                    ..Default::default()
                };
                emit(cue.clone())?;
                cues.push(cue);
            }
        }
        let language = if lang == "auto" && !cues.is_empty() {
            get_lang_str(self.state.full_lang_id_from_state())
                .map(|code| format!("language:{code}"))
        } else {
            None
        };
        Ok((cues, language))
    }
}
