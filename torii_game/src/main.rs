//! The game: starts the engine's application handler and drives its windows by
//! sending it events; for now a test harness for the engine.
//!
//! tend: torii / torii_game

use anyhow::Result;
use std::time::Duration;
use torii_engine::application_handler::{AppEvents, AppHandler, WindowIdentifier};

fn main() -> Result<()> {
    let mut app = AppHandler::new()?;
    app.error_callback = Some(Box::new(|err| eprintln!("torii: {err}")));

    // The event loop owns the main thread ; other threads talk to it through the proxy
    let proxy = app.event_loop_proxy.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(1));
        let _ = proxy.send_event(AppEvents::CreateAndResumeWindow(WindowIdentifier::Mask(
            0b10,
        )));
    });

    app.run_loop()?;
    Ok(())
}
