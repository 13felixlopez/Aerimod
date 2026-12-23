//! Visual presentation for the Aira mod Cast receiver.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use base64::Engine as _;
use serde_json::{Value, json};

pub const NAMESPACE: &str = "urn:x-cast:local.aira.mod.presentation";
pub const SETUP: &str = "https://13felixlopez.github.io/Aerimod/cast/setup.html";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Cover,
    Video,
    Lyrics,
    Party,
}

impl Mode {
    pub const ALL: [Self; 4] = [Self::Cover, Self::Video, Self::Lyrics, Self::Party];

    pub fn key(self) -> &'static str {
        match self {
            Self::Cover => "cover",
            Self::Video => "video",
            Self::Lyrics => "lyrics",
            Self::Party => "party",
        }
    }

    pub fn parse(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|mode| mode.key() == value)
            .unwrap_or_default()
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cover => crate::tr!("settings-cast-cover"),
            Self::Video => crate::tr!("settings-cast-video"),
            Self::Lyrics => crate::tr!("settings-cast-lyrics"),
            Self::Party => crate::tr!("settings-cast-party"),
        }
    }
}

static SAVED_APP_ID: Mutex<Option<String>> = Mutex::new(None);

pub fn parse_app_id(value: &str) -> Option<String> {
    let id = value.trim().to_ascii_uppercase();
    (id.len() == 8 && id.bytes().all(|byte| byte.is_ascii_hexdigit()) && id != "CC1AD845")
        .then_some(id)
}

fn default_app_id() -> Option<&'static str> {
    static APP_ID: OnceLock<Option<String>> = OnceLock::new();
    APP_ID
        .get_or_init(|| {
            std::env::var("AIRA_CAST_APP_ID")
                .ok()
                .or_else(|| option_env!("AIRA_CAST_APP_ID").map(str::to_owned))
                .and_then(|id| parse_app_id(&id))
        })
        .as_deref()
}

pub fn saved_app_id() -> Option<String> {
    SAVED_APP_ID.lock().unwrap().clone()
}

pub fn set_saved_app_id(id: Option<String>) {
    *SAVED_APP_ID.lock().unwrap() = id;
}

pub fn app_id() -> Option<String> {
    saved_app_id().or_else(|| default_app_id().map(str::to_owned))
}

pub fn configured() -> bool {
    SAVED_APP_ID.lock().unwrap().is_some() || default_app_id().is_some()
}

#[cfg(test)]
mod tests {
    use super::parse_app_id;

    #[test]
    fn the_cast_id_is_normalized_and_identifies_a_custom_receiver() {
        assert_eq!(parse_app_id(" ab1234cd ").as_deref(), Some("AB1234CD"));
        for invalid in ["", "CC1AD845", "1234567", "12345-78", "G1234567"] {
            assert_eq!(parse_app_id(invalid), None, "{invalid}");
        }
    }
}

#[derive(Default, PartialEq, Eq)]
pub struct Text {
    pub mode: Mode,
    pub track: String,
    pub title: String,
    pub artist: String,
    pub cover: String,
    pub lines: Vec<String>,
    pub active: Option<usize>,
    pub next: String,
}

#[derive(Default)]
struct Presentation {
    text: Option<Arc<Text>>,
    frame: Option<Arc<egui::ColorImage>>,
}

static PRESENTATION: Mutex<Presentation> = Mutex::new(Presentation {
    text: None,
    frame: None,
});

pub fn publish(text: Text) {
    let mut state = PRESENTATION.lock().unwrap();
    if state.text.as_deref() == Some(&text) {
        return;
    }
    if text.mode != Mode::Video
        || state
            .text
            .as_ref()
            .is_none_or(|old| old.track != text.track || old.mode != text.mode)
    {
        state.frame = None;
    }
    state.text = Some(Arc::new(text));
}

pub fn publish_frame(track: &str, image: &egui::ColorImage) {
    let mut state = PRESENTATION.lock().unwrap();
    if state
        .text
        .as_ref()
        .is_some_and(|text| text.mode == Mode::Video && text.track == track)
    {
        state.frame = Some(Arc::new(image.clone()));
    }
}

pub fn metadata() -> Value {
    let state = PRESENTATION.lock().unwrap();
    let Some(text) = &state.text else {
        return json!({"metadataType": 0, "title": "Aira mod"});
    };
    let mut meta = json!({
        "metadataType": 0,
        "title": if text.title.is_empty() { "Aira mod" } else { &text.title },
        "subtitle": text.artist,
    });
    if !text.cover.is_empty() {
        meta["images"] = json!([{ "url": text.cover }]);
    }
    meta
}

#[derive(Default)]
pub struct Sender {
    text: Option<Arc<Text>>,
    frame: Option<Arc<egui::ColorImage>>,
    next_frame: Option<Instant>,
    next_refresh: Option<Instant>,
}

impl Sender {
    pub fn send(
        &mut self,
        mut send: impl FnMut(&Value) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        let now = Instant::now();
        let (text, frame) = {
            let state = PRESENTATION.lock().unwrap();
            (state.text.clone(), state.frame.clone())
        };
        let Some(text) = text else { return Ok(()) };
        let changed = self
            .text
            .as_ref()
            .is_none_or(|last| !Arc::ptr_eq(last, &text));
        if changed || self.next_refresh.is_none_or(|at| now >= at) {
            if self
                .text
                .as_ref()
                .is_none_or(|last| last.track != text.track || last.mode != text.mode)
            {
                self.frame = None;
            }
            send(&json!({
                "type": "presentation", "mode": text.mode.key(), "track": text.track,
                "title": text.title, "artist": text.artist, "cover": text.cover,
                "lines": text.lines, "active": text.active,
                "next": text.next,
            }))?;
            self.text = Some(text.clone());
            self.next_refresh = Some(now + Duration::from_secs(2));
        }
        if let Some(frame) = frame
            && self.next_frame.is_none_or(|at| now >= at)
            && self
                .frame
                .as_ref()
                .is_none_or(|last| !Arc::ptr_eq(last, &frame))
        {
            if let Some(jpeg) = jpeg(&frame) {
                send(&json!({"type": "frame", "track": text.track, "jpeg": jpeg}))?;
            }
            self.frame = Some(frame);
            self.next_frame = Some(now + Duration::from_millis(100));
        }
        Ok(())
    }
}

fn jpeg(frame: &egui::ColorImage) -> Option<String> {
    let [width, height] = frame.size;
    if width == 0 || height == 0 {
        return None;
    }
    let scale = (432.0 / width as f64).min(288.0 / height as f64).min(1.0);
    let w = (width as f64 * scale).round().max(1.0) as usize;
    let h = (height as f64 * scale).round().max(1.0) as usize;
    let mut rgb = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            let pixel = frame.pixels[(y * height / h) * width + x * width / w];
            rgb.extend_from_slice(&[pixel.r(), pixel.g(), pixel.b()]);
        }
    }
    let mut bytes = Vec::new();
    for quality in [65, 40] {
        bytes.clear();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, quality)
            .encode(&rgb, w as u32, h as u32, image::ExtendedColorType::Rgb8)
            .ok()?;
        // Leave room for base64 and the Cast envelope within the 64 KiB message limit.
        if bytes.len() <= 44_000 {
            return Some(base64::engine::general_purpose::STANDARD.encode(&bytes));
        }
    }
    None
}
