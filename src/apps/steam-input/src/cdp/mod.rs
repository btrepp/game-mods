//! A minimal Chrome DevTools Protocol client: list a CEF instance's targets and
//! evaluate JavaScript in one. Pure message building/parsing sits beside the
//! two effectful edges (`fetch` = HTTP, `session` = websocket).

pub mod fetch;
pub mod pick;
pub mod reply;
pub mod request;
pub mod session;
pub mod target;
pub mod targets;
