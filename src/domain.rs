use std::time::Duration;

pub struct CaptionCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

impl CaptionCue {
    /// La pista debe estar ordenada por inicio. El extremo final es exclusivo.
    pub fn active_text(track: &[Self], position_ms: u64) -> &str {
        track[..track.partition_point(|cue| cue.start_ms <= position_ms)]
            .last()
            .filter(|cue| position_ms < cue.end_ms)
            .map_or("", |cue| cue.text.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WordTiming {
    pub text: String,
    pub start: Duration,
    pub end: Duration,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Transcript {
    pub language: String,
    pub words: Vec<WordTiming>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caption_follows_seek_and_clears_at_end() {
        let track = [CaptionCue {
            start_ms: 100,
            end_ms: 200,
            text: "你好".into(),
        }];
        for (ms, text) in [(99, ""), (100, "你好"), (200, ""), (150, "你好")] {
            assert_eq!(CaptionCue::active_text(&track, ms), text);
        }
    }
    #[test]
    fn word_timing_has_an_explicit_interval() {
        let word = WordTiming {
            text: "你好".into(),
            start: Duration::from_millis(100),
            end: Duration::from_millis(700),
        };
        assert!(word.end > word.start);
    }
}
