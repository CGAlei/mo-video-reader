pub trait Transport {
    fn toggle(&self);
    fn seek(&self, milliseconds: u64);
    fn volume(&self, gain: f64);
}

pub trait PlaybackView {
    fn snapshot(&self) -> Snapshot<'_>;
    fn with_frame(&self, display: &mut dyn FnMut(&[u8], u32, u32));
    fn track_label(&self) -> &str;
}

pub struct Snapshot<'a> {
    pub position_ms: u64,
    pub duration_s: u64,
    pub playing: bool,
    pub caption: &'a str,
    pub error: Option<String>,
}

pub struct Session<P> {
    pub current: Option<P>,
    gain: f64,
}

impl<P: Transport> Session<P> {
    pub fn new() -> Self {
        Self {
            current: None,
            gain: 1.0,
        }
    }
    pub fn attach(&mut self, player: P) {
        player.volume(self.gain);
        self.current = Some(player);
    }
    pub fn set_volume(&mut self, gain: f64) {
        self.gain = gain;
        if let Some(player) = &self.current {
            player.volume(gain);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    struct Probe(Cell<f64>);
    impl Transport for Probe {
        fn volume(&self, gain: f64) {
            self.0.set(gain);
        }
        fn toggle(&self) {}
        fn seek(&self, _: u64) {}
    }
    #[test]
    fn replacement_inherits_current_volume() {
        let mut session = Session::new();
        session.set_volume(0.4);
        session.attach(Probe(Cell::new(0.0)));
        assert_eq!(session.current.as_ref().unwrap().0.get(), 0.4);
        session.set_volume(0.2);
        assert_eq!(session.current.as_ref().unwrap().0.get(), 0.2);
        session.attach(Probe(Cell::new(1.0)));
        assert_eq!(session.current.as_ref().unwrap().0.get(), 0.2);
    }
}
