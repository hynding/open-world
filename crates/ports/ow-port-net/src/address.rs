//! Where a server is reached, and what proves it is that server.

use std::fmt;

/// The scheme of an address that names none.
pub const DEFAULT_SCHEME: &str = "ws";
/// What an invitation is called in the query of an address.
pub const INVITATION_PARAMETER: &str = "invitation";
/// What the address of a server is called in the query of a page's address.
const SERVER_PARAMETER: &str = "connect";
/// What a certificate's hash is given after in an address.
const HASH_MARK: &str = "sha256=";

/// The SHA-256 hash of a server's certificate, which tells a client exactly
/// which certificate to expect.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CertificateHash(pub [u8; 32]);

impl fmt::Display for CertificateHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl fmt::Debug for CertificateHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CertificateHash({self})")
    }
}

impl CertificateHash {
    /// Reads 64 hexadecimal digits, which may be parted by colons.
    pub fn parse(text: &str) -> Option<Self> {
        let digits: Vec<u8> = text
            .chars()
            .filter(|letter| *letter != ':')
            .map(|letter| letter.to_digit(16).map(|digit| digit as u8))
            .collect::<Option<_>>()?;
        if digits.len() != 64 {
            return None;
        }
        let mut hash = [0; 32];
        for (byte, pair) in hash.iter_mut().zip(digits.chunks(2)) {
            *byte = pair[0] * 16 + pair[1];
        }
        Some(Self(hash))
    }
}

/// The address of a server, such as `wss://example.org:7777` or
/// `https://192.0.2.7:7777/#sha256=...`.
///
/// The scheme says which transport to use; which schemes there are is the
/// application's business. An address may carry the hash of the server's
/// certificate. Then the client takes that certificate and no other, so a
/// server with no certificate from an authority is still known for sure by
/// whoever got the address from someone they trust.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ServerAddress {
    /// How to reach the server, in lower case, such as `ws`.
    pub scheme: String,
    /// The name or number of the machine. An IPv6 number has no brackets.
    pub host: String,
    /// The port.
    pub port: u16,
    /// The certificate to expect, when the address says.
    pub certificate: Option<CertificateHash>,
    /// The invitation to come in with, when the address has one.
    pub invitation: Option<String>,
}

/// What a parameter in the query of an address is, if it is there and says anything.
fn parameter(address: &str, name: &str) -> Option<String> {
    let (_, query) = address.split_once('?')?;
    let query = query.split('#').next().unwrap_or(query);
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, value)| *key == name && !value.is_empty())
        .map(|(_, value)| unescaped(value))
}

/// A text of an address with every `%` and two digits as the byte they stand for.
fn unescaped(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let [first, after @ ..] = rest {
        let digit = |place: usize| {
            let digit = after.get(place).copied().map(char::from)?;
            digit.to_digit(16)
        };
        match (first, digit(0), digit(1)) {
            (b'%', Some(high), Some(low)) => {
                bytes.push((high * 16 + low) as u8);
                rest = after.get(2..).unwrap_or_default();
            }
            _ => {
                bytes.push(*first);
                rest = after;
            }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

impl ServerAddress {
    /// Reads an address. One with no scheme is given [`DEFAULT_SCHEME`], and
    /// one with no port the port of the web for its scheme. A path is left out.
    ///
    /// The address of a page that joins a server is taken for that server's, so that
    /// a player can be sent either.
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim();
        let (whole, hash) = text.split_once('#').unwrap_or((text, ""));
        if let Some(server) = parameter(whole, SERVER_PARAMETER) {
            // Of a page's address, what follows the # is the server's.
            let hash = if hash.is_empty() || server.contains('#') {
                String::new()
            } else {
                format!("#{hash}")
            };
            if parameter(&server, SERVER_PARAMETER).is_some() {
                return Err(format!("{text}: a page's address in a page's address"));
            }
            let mut address = Self::parse(&format!("{server}{hash}"))?;
            let invitation = parameter(whole, INVITATION_PARAMETER);
            address.invitation = address.invitation.or(invitation);
            return Ok(address);
        }
        let (scheme, rest) = text.split_once("://").unwrap_or((DEFAULT_SCHEME, text));
        let scheme = scheme.to_ascii_lowercase();
        let (rest, fragment) = rest.split_once('#').unwrap_or((rest, ""));
        let certificate = if fragment.is_empty() {
            None
        } else {
            // A hash that does not read must not be passed over: the client
            // would then trust more than it was told to.
            Some(
                fragment
                    .strip_prefix(HASH_MARK)
                    .and_then(CertificateHash::parse)
                    .ok_or_else(|| {
                        format!("{text}: what follows # is not {HASH_MARK} and 64 digits")
                    })?,
            )
        };
        let machine = rest.split(['/', '?']).next().unwrap_or_default();
        let (host, port) = if let Some(rest) = machine.strip_prefix('[') {
            let (host, rest) = rest
                .split_once(']')
                .ok_or_else(|| format!("{text}: a [ with no ]"))?;
            match rest.strip_prefix(':') {
                Some(port) => (host, Some(port)),
                None if rest.is_empty() => (host, None),
                None => return Err(format!("{text}: {rest:?} after the ]")),
            }
        } else {
            match machine.split_once(':') {
                Some((host, port)) => (host, Some(port)),
                None => (machine, None),
            }
        };
        if host.is_empty() || host.contains(|c: char| c.is_whitespace() || c == '@') {
            return Err(format!("{text}: no machine is named"));
        }
        let port = match port {
            Some(port) => port
                .parse()
                .map_err(|_| format!("{text}: {port:?} is not a port"))?,
            None if scheme == "ws" || scheme == "http" => 80,
            None => 443,
        };
        Ok(Self {
            scheme,
            host: host.to_owned(),
            port,
            certificate,
            invitation: parameter(whole, INVITATION_PARAMETER),
        })
    }

    /// The machine and port, as a socket wants them: `example.org:7777` or
    /// `[::1]:7777`.
    pub fn machine(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    /// The same server and certificate over another transport.
    pub fn over(&self, scheme: &str) -> Self {
        Self {
            scheme: scheme.to_owned(),
            ..self.clone()
        }
    }
}

impl fmt::Display for ServerAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}://{}", self.scheme, self.machine())?;
        if let Some(invitation) = &self.invitation {
            write!(f, "/?{INVITATION_PARAMETER}={invitation}")?;
            return match &self.certificate {
                Some(hash) => write!(f, "#{HASH_MARK}{hash}"),
                None => Ok(()),
            };
        }
        match &self.certificate {
            Some(hash) => write!(f, "/#{HASH_MARK}{hash}"),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_read_and_written_the_same() {
        let hash = "ab".repeat(32);
        for text in [
            "ws://127.0.0.1:7777".to_owned(),
            "wss://example.org:443".to_owned(),
            "https://[2001:db8::1]:7777".to_owned(),
            format!("https://example.org:7777/#sha256={hash}"),
        ] {
            let address = ServerAddress::parse(&text).unwrap();
            assert_eq!(address.to_string(), text);
        }
    }

    #[test]
    fn an_invitation_goes_with_an_address() {
        let hash = "ab".repeat(32);
        for text in [
            "ws://127.0.0.1:7777/?invitation=abcd".to_owned(),
            format!("https://a:7777/?invitation=abcd#sha256={hash}"),
        ] {
            let address = ServerAddress::parse(&text).unwrap();
            assert_eq!(address.invitation.as_deref(), Some("abcd"));
            assert_eq!(address.to_string(), text);
        }
        let none = ServerAddress::parse("ws://a:1/?invitation=").unwrap();
        assert_eq!(none.invitation, None);
    }

    #[test]
    fn the_address_of_a_page_is_that_of_the_server_it_joins() {
        let hash = "ab".repeat(32);
        for page in [
            format!("https://earth.example/?connect=https://a:7777&invitation=abcd#sha256={hash}"),
            format!(
                "http://b:8080/x/?tiles=t&connect=https%3A%2F%2Fa%3A7777%2F%3Finvitation%3Dabcd#sha256={hash}"
            ),
        ] {
            assert_eq!(
                ServerAddress::parse(&page).unwrap().to_string(),
                format!("https://a:7777/?invitation=abcd#sha256={hash}")
            );
        }
        let nested = "https://a/?connect=https://b/?connect=ws://c";
        assert!(ServerAddress::parse(nested).is_err());
    }

    #[test]
    fn what_is_left_out_is_filled_in() {
        let plain = ServerAddress::parse(" 127.0.0.1:7777 ").unwrap();
        assert_eq!((plain.scheme.as_str(), plain.port), ("ws", 7777));
        let page = ServerAddress::parse("WSS://example.org/play?x=1").unwrap();
        assert_eq!(page.to_string(), "wss://example.org:443");
        assert_eq!(ServerAddress::parse("ws://a").unwrap().port, 80);
        assert_eq!(page.over("https").to_string(), "https://example.org:443");
    }

    #[test]
    fn a_hash_may_be_written_as_other_programs_do() {
        let spaced = vec!["0A"; 32].join(":");
        let address = ServerAddress::parse(&format!("https://a:1#sha256={spaced}")).unwrap();
        assert_eq!(address.certificate, Some(CertificateHash([10; 32])));
    }

    #[test]
    fn what_is_no_address_is_refused() {
        for text in [
            "",
            "ws://",
            "ws://:7777",
            "ws://a:port",
            "ws://a:99999",
            "https://[::1",
            "https://[::1]x",
            "https://user@a:1",
            // Never quietly less safe than what was asked for.
            "https://a:1#sha256=abcd",
            "https://a:1#sha1=abcd",
        ] {
            assert!(ServerAddress::parse(text).is_err(), "{text:?}");
        }
    }
}
