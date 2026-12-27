use crate::pet::INSTANT;

pub const PROTOCOL: u32 = 1;
pub const IDLE_MINUTES: u32 = 30;
pub const MARK: &str = "app";
pub const HIDE: &str = "hide";
pub const NOW: &str = "now";
pub const CHANGEABLE: [&str; 8] =
    ["look", "cursor", "speed", "nap_after", "max_fps", "sound", "paused", "updates"];
pub const PACES: [(&str, f32); 5] =
    [("Dawdle", 0.5), ("Relaxed", 0.75), ("Normal", 1.0), ("Quick", 1.5), ("Instant", INSTANT)];

const TOKEN_LETTERS: usize = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub [u32; 3]);

impl Version {
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.trim().trim_start_matches('v').split('.').map(|n| n.parse().ok());
        let version = [parts.next()??, parts.next()??, parts.next()??];
        parts.next().is_none().then_some(Version(version))
    }

    pub fn running() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [a, b, c] = self.0;
        write!(f, "{a}.{b}.{c}")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub protocol: u32,
    pub port: u16,
    pub token: String,
}

impl Address {
    pub fn new(port: u16, secret: [u8; TOKEN_LETTERS / 2]) -> Address {
        let token = secret.iter().map(|b| format!("{b:02x}")).collect();
        Address { protocol: PROTOCOL, port, token }
    }

    pub fn parse(text: &str) -> Option<Address> {
        let mut parts = text.trim().split('.');
        let (protocol, port, token) = (parts.next()?, parts.next()?, parts.next()?);
        let well_formed = token.len() == TOKEN_LETTERS
            && token.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            && parts.next().is_none();
        let port = port.parse().ok().filter(|p| *p > 0)?;
        well_formed.then_some(Address { protocol: protocol.parse().ok()?, port, token: token.into() })
    }

    pub fn host(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    pub fn url(&self, to: &str) -> String {
        format!("http://{}/{}/{to}", self.host(), self.token)
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.protocol, self.port, self.token)
    }
}

pub fn pairs(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.split(['\n', '&']).filter_map(|line| {
        let (key, value) = line.split('#').next()?.split_once('=')?;
        Some((key.trim(), value.trim()))
    })
}

pub fn query<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    pairs.into_iter().map(|(key, value)| format!("{key}={value}")).collect::<Vec<_>>().join("&")
}

pub fn slug(label: &str) -> String {
    let words = label.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty());
    words.map(str::to_ascii_lowercase).collect::<Vec<_>>().join("-")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;
    use std::collections::BTreeSet;

    #[test]
    fn newer_versions_are_recognised() {
        let v = |t: &str| Version::parse(t).unwrap();
        assert!(v("v0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("0.99.99"));
        assert_eq!(v("v0.2.0").to_string(), "0.2.0");
        for junk in ["", "v1", "1.2", "1.2.3.4", "1.2.x", "nightly"] {
            assert_eq!(Version::parse(junk), None, "{junk}");
        }
    }

    #[test]
    fn addresses_round_trip_and_nothing_else_is_an_address() {
        let address = Address::new(51234, [0xA7; 16]);
        assert_eq!(Address::parse(&address.to_string()), Some(address.clone()));
        let token = &address.token;
        for junk in [
            String::new(),
            "cat.ginger".into(),
            format!("1.0.{token}"),
            format!("1.99999.{token}"),
            format!("1.80.{token}.x"),
            format!("1.80.{}", &token[1..]),
            format!("1.80.{}/", &token[1..]),
            format!("1.80@example.{token}"),
        ] {
            assert_eq!(Address::parse(&junk), None, "{junk}");
        }
    }

    #[test]
    fn settings_text_and_queries_read_the_same() {
        let text = "# hello\nlook = cat.ginger\n???\nspeed = 1.5 # fast\n";
        let read: Vec<_> = pairs(text).collect();
        assert_eq!(read, [("look", "cat.ginger"), ("speed", "1.5")]);
        assert_eq!(pairs(&query(read.clone())).collect::<Vec<_>>(), read);
    }

    #[test]
    fn every_trick_has_its_own_name_in_a_web_address() {
        for species in Species::ALL {
            let moves = species.habits().moves;
            let mut names: BTreeSet<String> = moves.iter().map(|m| slug(m.label)).collect();
            assert!(names.iter().all(|n| !n.is_empty()));
            names.insert(HIDE.into());
            assert_eq!(names.len(), moves.len() + 1, "{}", species.id());
        }
        assert_eq!(slug("Shake it off!"), "shake-it-off");
    }
}
