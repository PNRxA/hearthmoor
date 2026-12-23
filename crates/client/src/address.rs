//! What a player may type into the "join" box.

use hm_protocol::DEFAULT_PORT;
use hm_words::say;
use std::net::Ipv6Addr;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub secure: bool,
    /// Without brackets, also for IPv6.
    pub host: String,
    pub port: u16,
    /// Starts with a slash.
    pub path: String,
}

impl Address {
    /// Accepts `host`, `host:port`, IPv6 with or without brackets, and `ws://` or `wss://` URLs.
    /// The port defaults to the game's, except for `wss://`, which is usually behind a web server on 443.
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim();
        let (secure, rest) = match text.split_once("://") {
            None => (false, text),
            Some((s, r)) if s.eq_ignore_ascii_case("ws") => (false, r),
            Some((s, r)) if s.eq_ignore_ascii_case("wss") => (true, r),
            Some((s, _)) => {
                return Err(say!(
                    "Addresses start with ws:// or wss://, not {start}",
                    start = format!("{s}://")
                ));
            }
        };
        let (authority, path) = match rest.find('/') {
            Some(i) => rest.split_at(i),
            None => (rest, "/"),
        };
        let bad = || say!("\"{text}\" is not a server address", text);
        let (host, port) = if let Some(v6) = authority.strip_prefix('[') {
            let (host, after) = v6.split_once(']').ok_or_else(bad)?;
            host.parse::<Ipv6Addr>().map_err(|_| bad())?;
            match after {
                "" => (host, None),
                _ => (host, Some(after.strip_prefix(':').ok_or_else(bad)?)),
            }
        } else if authority.parse::<Ipv6Addr>().is_ok() {
            (authority, None)
        } else {
            match authority.split_once(':') {
                Some((host, port)) => (host, Some(port)),
                None => (authority, None),
            }
        };
        if host.is_empty() && port.is_none() {
            return Err(say!("Type a server address first"));
        }
        let legal = |c: char| c.is_alphanumeric() || "-._:".contains(c);
        if host.is_empty() || !host.chars().all(legal) || path.contains(char::is_whitespace) {
            return Err(bad());
        }
        let port = match port {
            None if secure => 443,
            None => DEFAULT_PORT,
            Some(p) => match p.parse() {
                Ok(p) if p != 0 => p,
                _ => return Err(say!("\"{text}\" is not a port number", text = p)),
            },
        };
        Ok(Self {
            secure,
            host: host.into(),
            port,
            path: path.into(),
        })
    }

    pub fn url(&self) -> String {
        let scheme = if self.secure { "wss" } else { "ws" };
        format!("{scheme}://{}{}", self, self.path)
    }

    /// The same text for every spelling of this address.
    pub fn canonical(&self) -> String {
        let host = match self.host.parse::<Ipv6Addr>() {
            Ok(ip) => ip.to_string(),
            Err(_) => self.host.trim_end_matches('.').to_lowercase(),
        };
        Self { host, ..self.clone() }.url()
    }
}

/// `host:port`, with brackets where needed.
impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.host.contains(':') {
            write!(f, "[{}]:{}", self.host, self.port)
        } else {
            write!(f, "{}:{}", self.host, self.port)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts() {
        for (text, url) in [
            ("example.org", "ws://example.org:7777/"),
            ("  10.0.0.2:9000 ", "ws://10.0.0.2:9000/"),
            ("::1", "ws://[::1]:7777/"),
            ("[::1]", "ws://[::1]:7777/"),
            ("[fe80::1]:81", "ws://[fe80::1]:81/"),
            ("ws://a.b", "ws://a.b:7777/"),
            ("ws://[::1]:5/x", "ws://[::1]:5/x"),
            ("WSS://a.b", "wss://a.b:443/"),
            ("wss://a.b:8443/play/1", "wss://a.b:8443/play/1"),
        ] {
            assert_eq!(Address::parse(text).unwrap().url(), url, "{text}");
        }
    }

    #[test]
    fn spellings_of_one_address() {
        let same = |a: &str, b: &str| Address::parse(a).unwrap().canonical() == Address::parse(b).unwrap().canonical();
        assert!(same("Example.org.", "ws://example.org:7777/"));
        assert!(same("[0:0::1]:7777", "::1"));
        assert!(same("wss://a.b", "WSS://A.b:443"));
        for other in ["a.b:7778", "wss://a.b:7777", "a.c", "ws://a.b/x"] {
            assert!(!same("a.b", other), "{other}");
        }
    }

    #[test]
    fn refuses() {
        for text in [
            "",
            "  ",
            "ws://",
            ":7777",
            "a:b",
            "a:0",
            "a:70000",
            "a:1:2",
            "[::1",
            "[::1]x",
            "[abc]",
            "http://a.b",
            "a b",
            "me@host",
            "a?b",
            "ws://a/b c",
        ] {
            assert!(Address::parse(text).is_err(), "{text}");
        }
    }
}
