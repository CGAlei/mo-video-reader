use crate::playback::{PlaybackView, Snapshot, Transport};
use gst::prelude::*;
use gstreamer as gst;
use gstreamer_app::AppSink;

pub struct Player {
    captions: crate::captions::Captions,
    pipeline: gst::Element,
    sink: AppSink,
    _media: tempfile::TempDir,
}

impl Player {
    pub fn new(media: tempfile::TempDir) -> Result<Self, Box<dyn std::error::Error>> {
        let uri = url::Url::from_file_path(media.path().join("video.mkv"))
            .map_err(|_| "Ruta temporal inválida")?;
        let sink = AppSink::builder()
            .caps(
                &gst::Caps::builder("video/x-raw")
                    .field("format", "RGBA")
                    .build(),
            )
            .max_buffers(1)
            .drop(true)
            .build();
        let pipeline = gst::ElementFactory::make("playbin")
            .property("uri", uri.as_str())
            .property("video-sink", &sink)
            .build()?;
        let player = Self {
            captions: crate::captions::Captions::load(media.path()),
            pipeline,
            sink,
            _media: media,
        };
        player.pipeline.set_state(gst::State::Playing)?;
        Ok(player)
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

impl Transport for Player {
    fn toggle(&self) {
        let state = if self.pipeline.current_state() == gst::State::Playing {
            gst::State::Paused
        } else {
            gst::State::Playing
        };
        let _ = self.pipeline.set_state(state);
    }
    fn seek(&self, milliseconds: u64) {
        let _ = self.pipeline.seek_simple(
            gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT,
            gst::ClockTime::from_mseconds(milliseconds),
        );
    }
    fn volume(&self, gain: f64) {
        self.pipeline.set_property("volume", gain);
    }
}
impl PlaybackView for Player {
    fn track_label(&self) -> &str {
        &self.captions.label
    }
    fn snapshot(&self) -> Snapshot<'_> {
        let mut error = None;
        for msg in self.pipeline.bus().unwrap().iter() {
            match msg.view() {
                gst::MessageView::Error(e) => {
                    error = Some(e.error().to_string());
                    let _ = self.pipeline.set_state(gst::State::Ready);
                }
                gst::MessageView::Eos(_) => {
                    let _ = self.pipeline.set_state(gst::State::Paused);
                    let _ = self
                        .pipeline
                        .seek_simple(gst::SeekFlags::FLUSH, gst::ClockTime::ZERO);
                }
                _ => {}
            }
        }
        let pos = self
            .pipeline
            .query_position::<gst::ClockTime>()
            .map_or(0, |v| v.mseconds());
        Snapshot {
            position_ms: pos,
            duration_s: self
                .pipeline
                .query_duration::<gst::ClockTime>()
                .map_or(0, |v| v.seconds()),
            playing: self.pipeline.current_state() == gst::State::Playing,
            caption: self.captions.at(pos),
            error,
        }
    }
    fn with_frame(&self, display: &mut dyn FnMut(&[u8], u32, u32)) {
        if let Some(s) = self.sink.try_pull_sample(gst::ClockTime::ZERO)
            && let Some(c) = s.caps().and_then(|c| c.structure(0))
            && let (Ok(x), Ok(y)) = (c.get::<i32>("width"), c.get::<i32>("height"))
            && let Some(b) = s.buffer()
            && let Ok(m) = b.map_readable()
            && x > 0
            && y > 0
            && m.len() == x as usize * y as usize * 4
        {
            display(m.as_slice(), x as u32, y as u32);
        }
    }
}
