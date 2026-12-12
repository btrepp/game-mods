//! Where Steam's CEF remote-debugging server listens.

use anyhow::{Result, bail};
use std::fmt;
use std::str::FromStr;

/// `host:port`. Invariant: both parts present and the port is a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    host: String,
    port: u16,
}

impl Endpoint {
    pub fn new(host: &str, port: u16) -> Result<Self> {
        if host.is_empty() {
            bail!("empty host");
        }
        Ok(Self {
            host: host.to_string(),
            port,
        })
    }
}

impl FromStr for Endpoint {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        let (host, port) = s
            .rsplit_once(':')
            .ok_or_else(|| anyhow::anyhow!("expected host:port, got {s}"))?;
        Endpoint::new(host, port.parse()?)
    }
}

impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.host, self.port)
    }
}

/// Steam listens on localhost:8080; reach a remote one with `ssh -L 8080:localhost:8080`.
pub fn default_endpoint() -> Result<Endpoint> {
    Endpoint::new("127.0.0.1", 8080)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints() -> Result<()> {
        let e: Endpoint = "localhost:9222".parse()?;
        assert_eq!(e.to_string(), "localhost:9222");
        Ok(())
    }

    #[test]
    fn rejects_bad_input() {
        assert!("localhost".parse::<Endpoint>().is_err());
        assert!(":80".parse::<Endpoint>().is_err());
        assert!("h:notaport".parse::<Endpoint>().is_err());
    }
}
