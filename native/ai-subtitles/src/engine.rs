//! The b5907 Windows x64 ABI, pinned to the two official DLLs. Keep a single
//! context for the lifetime of the service (one worker per playback session).
use super::*;
use libloading::Library;
use sha2::{Digest, Sha256};
use std::ffi::{CStr, CString, c_char, c_void};
use std::path::PathBuf;
type Ptr = *mut c_void;
#[repr(C)]
struct ContextParams {
    gpu: bool,
    flash: bool,
    device: i32,
    dtw: bool,
    preset: i32,
    top: i32,
    count: usize,
    heads: Ptr,
    memory: usize,
}
// Layout from include/whisper.h. Untouched values are initialized by the DLL.
// All pointer slots, including callbacks, are 64 bits on Windows x64.
#[repr(C)]
struct Params {
    strategy: i32,
    threads: i32,
    text_ctx: i32,
    offset: i32,
    duration: i32,
    translate: bool,
    no_context: bool,
    no_timestamps: bool,
    single: bool,
    special: bool,
    progress: bool,
    realtime: bool,
    timestamps: bool,
    token_times: bool,
    thresholds: [f32; 2],
    max_len: i32,
    split: bool,
    max_tokens: i32,
    debug: bool,
    audio_ctx: i32,
    tdrz: bool,
    regex: Ptr,
    prompt: Ptr,
    carry: bool,
    tokens: Ptr,
    n_tokens: i32,
    language: *const c_char,
    detect: bool,
    blank: bool,
    nst: bool,
    sampling: [f32; 7],
    best_of: i32,
    beam_size: i32,
    patience: f32,
    new_segment: Option<unsafe extern "C" fn(Ptr, Ptr, i32, Ptr)>,
    new_segment_user: Ptr,
    callbacks: [Ptr; 8],
    grammar: Ptr,
    n_rules: usize,
    start: usize,
    penalty: f32,
    vad: bool,
    vad_model: Ptr,
    vad_params: [u32; 6],
}
const _: () = {
    assert!(std::mem::size_of::<ContextParams>() == 48);
    assert!(std::mem::offset_of!(Params, language) == 104);
    assert!(std::mem::offset_of!(Params, new_segment) == 160);
    assert!(std::mem::size_of::<Params>() == 304);
};

type Time = unsafe extern "C" fn(Ptr, i32) -> i64;
struct Segments<'a> {
    count: unsafe extern "C" fn(Ptr) -> i32,
    text: unsafe extern "C" fn(Ptr, i32) -> *const c_char,
    begin: Time,
    end: Time,
    offset: u64,
    bounds: std::ops::Range<u64>,
    next: i32,
    cues: Vec<Cue>,
    emit: &'a mut dyn FnMut(Cue) -> std::io::Result<()>,
    failed: bool,
}
impl Segments<'_> {
    // SAFETY: the caller owns the synchronous whisper_full invocation and its
    // default state. Copy each C string before the decoder changes segments.
    unsafe fn flush(&mut self, ctx: Ptr) -> std::io::Result<()> {
        let count = unsafe { (self.count)(ctx) };
        while self.next < count {
            let i = self.next;
            self.next += 1;
            let ptr = unsafe { (self.text)(ctx, i) };
            if ptr.is_null() {
                continue;
            }
            let line = unsafe { CStr::from_ptr(ptr) }.to_string_lossy();
            let line = line.trim();
            let timestamp = |t: i64| {
                self.offset
                    .saturating_add((t.max(0) as u64).saturating_mul(10))
            };
            let start_ms = timestamp(unsafe { (self.begin)(ctx, i) }).max(self.bounds.start);
            let end_ms = timestamp(unsafe { (self.end)(ctx, i) }).min(self.bounds.end);
            if dialogue(line) && end_ms > start_ms {
                let cue = Cue {
                    start_ms,
                    end_ms,
                    text: line.into(),
                    ..Default::default()
                };
                (self.emit)(cue.clone())?;
                self.cues.push(cue);
            }
        }
        Ok(())
    }
}
// b5907 calls this synchronously on the decoding thread. Never unwind into C.
unsafe extern "C" fn on_segment(ctx: Ptr, _state: Ptr, _new: i32, user: Ptr) {
    let sink = unsafe { &mut *user.cast::<Segments<'_>>() };
    if !sink.failed {
        sink.failed = !matches!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { sink.flush(ctx) })),
            Ok(Ok(()))
        );
    }
}

pub struct Engine {
    ctx: Ptr,
    free: unsafe extern "C" fn(Ptr),
    dll: Library,
    _ggml: Library,
    exe: PathBuf,
    model: PathBuf,
    device: String,
}
impl Drop for Engine {
    fn drop(&mut self) {
        // The DLL is still loaded here. A context is neither shared nor cloned.
        unsafe { (self.free)(self.ctx) }
    }
}

impl Engine {
    pub fn open(exe: &Path, model: &Path, device: &str) -> Result<Option<Self>> {
        let dir = exe.parent().context("Missing runtime directory")?;
        let dll_path = dir.join("whisper.dll");
        if !dll_path.is_file() {
            return Ok(None);
        }
        let hash = hex::encode(Sha256::digest(std::fs::read(&dll_path)?));
        let cuda = match hash.as_str() {
            "9b97c86cc0980bf630c673916b2ab7a3f8f591bc8ed59361210d21d111b61e79" => false,
            "c7d9775804955884e1a12bb2cdefb92d66150e5ddd15fee9d665737cc380c842" => true,
            _ => return Ok(None), // Custom builds keep the CLI compatibility path.
        };
        let gpu = device != "cpu";
        ensure!(!gpu || cuda, "CUDA runtime required");
        let index = if gpu {
            device.parse::<u16>()? as i32
        } else {
            0
        };
        let directory = CString::new(dir.to_str().context("Invalid runtime path")?)?;
        let path = CString::new(model.to_str().context("Invalid model path")?)?;
        // Only accept the exact release ABI. The Windows loader must also find
        // dependencies of dynamically loaded ggml backends next to whisper.dll.
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn SetDllDirectoryW(dir: *const u16) -> i32;
            }
            let wide: Vec<_> = dir.as_os_str().encode_wide().chain([0]).collect();
            ensure!(
                unsafe { SetDllDirectoryW(wide.as_ptr()) } != 0,
                "Runtime directory unavailable"
            );
        }
        // SAFETY: functions below use the b5907 C API. No borrowed library
        // symbol or data pointer is returned to the host. Paths live through init.
        unsafe {
            let ggml = Library::new(dir.join("ggml.dll"))?;
            let dll = Library::new(dll_path)?;
            ggml.get::<unsafe extern "C" fn(*const c_char)>(b"ggml_backend_load_all_from_path\0")?(
                directory.as_ptr(),
            );
            if gpu {
                let name = CString::new(format!("CUDA{index}"))?;
                let find = ggml.get::<unsafe extern "C" fn(*const c_char) -> Ptr>(
                    b"ggml_backend_dev_by_name\0",
                )?;
                ensure!(
                    !find(name.as_ptr()).is_null(),
                    "Selected CUDA device is unavailable"
                );
            }
            let mut p = dll.get::<unsafe extern "C" fn() -> ContextParams>(
                b"whisper_context_default_params\0",
            )?();
            p.gpu = gpu;
            p.device = index;
            let free = *dll.get(b"whisper_free\0")?;
            let ctx = dll.get::<unsafe extern "C" fn(*const c_char, ContextParams) -> Ptr>(
                b"whisper_init_from_file_with_params\0",
            )?(path.as_ptr(), p);
            ensure!(
                !ctx.is_null(),
                "Cannot initialize the selected Whisper model"
            );
            Ok(Some(Self {
                ctx,
                free,
                dll,
                _ggml: ggml,
                exe: exe.into(),
                model: model.into(),
                device: device.into(),
            }))
        }
    }
    pub fn run(
        &self,
        req: &Request,
        pcm: &[u8],
        offset: u64,
        bounds: std::ops::Range<u64>,
        emit: &mut dyn FnMut(Cue) -> std::io::Result<()>,
    ) -> Result<(Vec<Cue>, Option<String>)> {
        ensure!(
            Path::new(option(req, "whisper")?) == self.exe
                && Path::new(option(req, "weights")?) == self.model
                && option(req, "device")? == self.device,
            "Restart speech recognition after changing engine, device or model"
        );
        let samples: Vec<_> = pcm
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| i16::from_le_bytes(*pair) as f32 / 32768.)
            .collect();
        let language = CString::new(option(req, "language")?)?;
        // SAFETY: sequential worker, one live context, bounded PCM length. Copy
        // all result strings before the next call invalidates the segment data.
        unsafe {
            let dll = &self.dll;
            let ctx = self.ctx;
            let mut p = dll
                .get::<unsafe extern "C" fn(i32) -> Params>(b"whisper_full_default_params\0")?(
                0
            );
            p.no_context = true;
            p.progress = false;
            p.timestamps = false;
            p.language = language.as_ptr();
            p.token_times = true;
            p.max_len = 88;
            p.split = true;
            let mut sink = Segments {
                count: *dll.get(b"whisper_full_n_segments\0")?,
                text: *dll.get(b"whisper_full_get_segment_text\0")?,
                begin: *dll.get(b"whisper_full_get_segment_t0\0")?,
                end: *dll.get(b"whisper_full_get_segment_t1\0")?,
                offset,
                bounds,
                next: 0,
                cues: Vec::new(),
                emit,
                failed: false,
            };
            p.new_segment = Some(on_segment);
            p.new_segment_user = std::ptr::from_mut(&mut sink).cast();
            let full = dll.get::<unsafe extern "C" fn(Ptr, Params, *const f32, i32) -> i32>(
                b"whisper_full\0",
            )?;
            ensure!(
                full(ctx, p, samples.as_ptr(), samples.len() as i32) == 0,
                "Whisper recognition failed"
            );
            ensure!(!sink.failed, "Cannot send segment");
            sink.flush(ctx)?;
            let cues = sink.cues;
            let mut message = None;
            if language.as_bytes() == b"auto" && !cues.is_empty() {
                let id =
                    dll.get::<unsafe extern "C" fn(Ptr) -> i32>(b"whisper_full_lang_id\0")?(ctx);
                let name = dll
                    .get::<unsafe extern "C" fn(i32) -> *const c_char>(b"whisper_lang_str\0")?(
                    id
                );
                if !name.is_null() {
                    message = Some(format!(
                        "language:{}",
                        CStr::from_ptr(name).to_string_lossy()
                    ));
                }
            }
            Ok((cues, message))
        }
    }
}
