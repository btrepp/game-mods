//! Effect edge: one websocket round-trip that evaluates an expression.

use super::reply::evaluate_reply;
use super::request::evaluate;
use anyhow::{Context, Result, anyhow};
use serde_json::Value;
use tungstenite::Message;

/// One request per connection, so the id is always 1.
const ID: u64 = 1;

pub fn eval(ws_url: &str, expression: &str) -> Result<Value> {
    let (mut ws, _) = tungstenite::connect(ws_url).with_context(|| format!("connect {ws_url}"))?;
    ws.send(Message::text(evaluate(ID, expression)))?;
    loop {
        if let Some(out) = text_of(ws.read()?)?.and_then(|t| evaluate_reply(ID, &t)) {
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
