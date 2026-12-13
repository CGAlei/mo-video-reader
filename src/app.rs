use crate::playback::{PlaybackView, Session, Transport};
use slint::ComponentHandle;
use std::{cell::RefCell, rc::Rc, sync::mpsc, time::Duration};

slint::slint! { #[edition = "1.19"] export { MainWindow } from "ui/player.slint"; }

pub fn run<M: Send + 'static, P: Transport + PlaybackView + 'static>(
    resolve: fn(&str) -> Result<M, String>,
    open: fn(M) -> Result<P, Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let window = MainWindow::new()?;
    let player = Rc::new(RefCell::new(Session::<P>::new()));
    let (tx, rx) = mpsc::channel();
    let weak = window.as_weak();
    window.on_open(move |url| {
        let Some(w) = weak.upgrade() else { return };
        w.set_loading(true);
        w.set_status("Preparando el video y el audio…".into());
        let tx = tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(resolve(url.as_str()));
        });
    });
    let p = player.clone();
    window.on_toggle(move || {
        if let Some(p) = p.borrow().current.as_ref() {
            p.toggle();
        }
    });
    let p = player.clone();
    window.on_seek(move |v| {
        if let Some(p) = p.borrow().current.as_ref() {
            p.seek((v * 1000.) as u64);
        }
    });
    let p = player.clone();
    window.on_volume(move |v| p.borrow_mut().set_volume(v as f64));
    let weak = window.as_weak();
    window.on_fullscreen(move || {
        if let Some(w) = weak.upgrade() {
            w.window().set_fullscreen(!w.window().is_fullscreen());
        }
    });
    let weak = window.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(16),
        move || {
            let Some(w) = weak.upgrade() else { return };
            if let Ok(result) = rx.try_recv() {
                w.set_loading(false);
                match result.and_then(|media| open(media).map_err(|e| e.to_string())) {
                    Ok(p) => {
                        w.set_track_label(p.track_label().into());
                        player.borrow_mut().attach(p);
                        w.set_status("".into());
                    }
                    Err(e) => w.set_status(e.into()),
                }
            }
            let guard = player.borrow();
            let Some(p) = guard.current.as_ref() else {
                return;
            };
            let state = p.snapshot();
            if let Some(error) = state.error {
                w.set_status(error.into());
            }
            let caption = state.caption;
            if w.get_caption().as_str() != caption {
                w.set_caption(caption.into());
            }
            let pos = state.position_ms / 1000;
            let len = state.duration_s;
            w.set_playing(state.playing);
            w.set_seconds(pos as f32);
            w.set_total(len as f32);
            w.set_clock(
                format!(
                    "{}:{:02} / {}:{:02}",
                    pos / 60,
                    pos % 60,
                    len / 60,
                    len % 60
                )
                .into(),
            );
            p.with_frame(&mut |rgba, x, y| {
                let pixels =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(rgba, x, y);
                w.set_frame(slint::Image::from_rgba8(pixels));
            });
        },
    );
    window.run()?;
    Ok(())
}
