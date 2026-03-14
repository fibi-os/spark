#![allow(unused_variables)]
mod logger;
mod state;

use anyhow::{Context, Result};
use logger::init_logger;
use smithay::{
    reexports::{
        calloop::{EventLoop, LoopHandle},
        wayland_server::{Display, DisplayHandle},
    },
    wayland::socket::ListeningSocketSource,
};
use state::State;
use std::{ffi::OsString, mem::drop};
use tracing::info;

/// Starts the Spark Compositor
pub fn start_spark() -> Result<()> {
    init_logger()?;
    info!("Starting Spark Compositor...");

    let mut event_loop: EventLoop<State> =
        EventLoop::try_new().with_context(|| "Failed to create event loop")?;
    let (display, socket) = init_wayland_display(&mut event_loop.handle())?;
    let mut state = State::new(socket);

    event_loop.run(None, &mut state, |state| {})?;

    drop(event_loop);
    drop(state);

    Ok(())
}

fn init_wayland_display(loop_handle: &mut LoopHandle<State>) -> Result<(DisplayHandle, OsString)> {
    let display: Display<State> = Display::new().unwrap();
    let display_handle = display.handle();

    let source = ListeningSocketSource::new_auto().unwrap();
    let socket_name = source.socket_name().to_os_string();
    info!("Listening on : {:?}", socket_name);

    loop_handle
        .insert_source(source, |client_stream, _, state| {
            todo!("Init wayland socket source");
        })
        .with_context(|| "Failed to init wayland socket source")?;

    Ok((display_handle, socket_name))
}
