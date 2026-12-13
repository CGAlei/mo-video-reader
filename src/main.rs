mod app;
mod captions;
mod playback;
mod player;
mod youtube;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    gstreamer::init()?;
    app::run(youtube::resolve, player::Player::new)?;
    Ok(())
}
