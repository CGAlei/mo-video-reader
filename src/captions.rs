use mo_video_reader::domain::CaptionCue;
use serde_json::Value;
use std::path::Path;

#[derive(Default)]
pub struct Captions {
    cues: Vec<CaptionCue>,
    pub label: String,
}
impl Captions {
    pub fn load(dir: &Path) -> Self {
        for file in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = file.file_name();
            let Some(lang) = name
                .to_str()
                .and_then(|n| n.strip_prefix("video."))
                .and_then(|n| n.strip_suffix(".json3"))
            else {
                continue;
            };
            if let Ok(bytes) = std::fs::read(file.path())
                && let Ok(data) = serde_json::from_slice(&bytes)
            {
                let cues = Self::parse(&data);
                if !cues.is_empty() {
                    return Self {
                        cues,
                        label: format!("Subtítulos · {lang}"),
                    };
                }
            }
        }
        Self {
            label: if dir.join("caption-error").exists() {
                "Error al descargar subtítulos"
            } else {
                "Sin subtítulos disponibles"
            }
            .into(),
            ..Self::default()
        }
    }
    fn parse(data: &Value) -> Vec<CaptionCue> {
        let mut cues = Vec::new();
        for event in data["events"].as_array().into_iter().flatten() {
            let (Some(start), Some(duration)) =
                (event["tStartMs"].as_u64(), event["dDurationMs"].as_u64())
            else {
                continue;
            };
            let line: String = event["segs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| s["utf8"].as_str())
                .collect();
            if duration > 0 && !line.trim().is_empty() {
                cues.push(CaptionCue {
                    start_ms: start,
                    end_ms: start.saturating_add(duration),
                    text: line.trim().to_owned(),
                });
            }
        }
        cues.sort_by_key(|cue| cue.start_ms);
        cues
    }
    pub fn at(&self, ms: u64) -> &str {
        CaptionCue::active_text(&self.cues, ms)
    }
}
