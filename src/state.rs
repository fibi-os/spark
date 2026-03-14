use std::ffi::OsString;

pub struct State {
    pub socket_name: OsString,
}

impl State {
    pub fn new(socket_name: OsString) -> Self {
        Self { socket_name }
    }
}
