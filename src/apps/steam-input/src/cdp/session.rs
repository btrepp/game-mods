//! Effect edge: one websocket round-trip that evaluates an expression.

use super::reply::evaluate_reply;
use super::request::evaluate;
use crate::endpoint::Endpoint;
use anyhow::{Context, Result, anyhow};
use serde_json::Value;
use std::net::TcpStream;
use std::time::Duration;
use tungstenite::Message;

/// One request per connection, so the id is always 1.
const ID: u64 = 1;

/// A JS promise that never settles must not hang the CLI.
const REPLY_TIMEOUT: Duration = Duration::from_secs(20);

pub fn eval(at: &Endpoint, ws_url: &str, expression: &str) -> Result<Value> {
    let stream = TcpStream::connect(at.to_string()).with_context(|| format!("connect {at}"))?;
    stream.set_read_timeout(Some(REPLY_TIMEOUT))?;
    let (mut ws, _) =
        tungstenite::client(ws_url, stream).with_context(|| format!("websocket {ws_url}"))?;
    ws.send(Message::text(evaluate(ID, expression)))?;
    loop {
        let msg = ws
            .read()
            .with_context(|| format!("no reply within {}s", REPLY_TIMEOUT.as_secs()))?;
        if let Some(out) = text_of(msg)?.and_then(|t| evaluate_reply(ID, &t)) {
            let _closed = ws.close(None);
            return out;
        }
    }
}

/// The text of a message, `None` for control/binary frames, an error once closed.
fn text_of(msg: Message) -> Result<Option<String>> {
    match msg {
        Message::Text(t) => Ok(Some(t.to_string())),
        Message::Close(_) => Err(anyhow!("CEF closed the connection")),
        Message::Binary(_) | Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => Ok(None),
    }
}
