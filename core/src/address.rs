use std::path::Path;
use url::{Host, Url};

pub const HOME: &str = "browser://start/";
pub const FIXTURES: &str = "browser://fixtures/";

pub fn address(input: &str) -> Result<String, &'static str> {
    let raw = input.trim();
    if raw.is_empty() || raw.chars().any(char::is_control) {
        return Err("Enter a web address or an absolute file path.");
    }
    if Path::new(raw).is_absolute() {
        return Url::from_file_path(raw)
            .map(String::from)
            .map_err(|_| "Invalid file path.");
    }
    let invalid = "Check the address and port number.";
    let mut url = if raw
        .split_once("://")
        .is_some_and(|(scheme, _)| !scheme.contains(['/', '?', '#']))
    {
        Url::parse(raw).map_err(|_| invalid)?
    } else {
        let guessed = Url::parse(&format!("https://{raw}")).map_err(|_| invalid)?;
        let local = match guessed.host() {
            Some(Host::Ipv4(ip)) => ip.is_loopback(),
            Some(Host::Ipv6(ip)) => ip.is_loopback(),
            Some(Host::Domain(name)) => name == "localhost",
            None => false,
        };
        if local {
            Url::parse(&format!("http://{raw}")).map_err(|_| invalid)?
        } else {
            guessed
        }
    };
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Remove credentials from the address.");
    }
    match url.scheme() {
        "https" | "http" if url.has_host() => (),
        "file" if url.host().is_none() => (),
        "browser" if matches!(url.host_str(), Some("start" | "fixtures")) => {
            if url.path().is_empty() {
                url.set_path("/");
            }
        }
        _ => return Err("Use HTTP, HTTPS, a local file or a built-in page."),
    }
    Ok(url.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_hosts_and_paths() {
        assert_eq!(
            address(" Example.org/a b ").unwrap(),
            "https://example.org/a%20b"
        );
        assert_eq!(
            address("http://a.test:8000/?b#c").unwrap(),
            "http://a.test:8000/?b#c"
        );
        assert_eq!(address("browser://fixtures").unwrap(), FIXTURES);
        assert_eq!(
            address("example.org/https://x").unwrap(),
            "https://example.org/https://x"
        );
    }

    #[test]
    fn defaults_loopback_to_http() {
        for host in [
            "localhost:3000",
            "localhost:443",
            "127.0.0.1:8080",
            "[::1]:9000",
        ] {
            assert_eq!(address(host).unwrap(), format!("http://{host}/"));
        }
        assert_eq!(address("https://localhost").unwrap(), "https://localhost/");
    }

    #[test]
    fn rejects_unsupported_or_malformed_input() {
        for bad in [
            "",
            "bad address",
            "javascript:alert(1)",
            "data:text/plain,a",
            "ftp://example.com",
            "file://remote/share",
            "https://user:pass@host",
            "browser://unknown/",
            "localhost:90000",
            "a\nb",
        ] {
            assert!(address(bad).is_err(), "{bad}");
        }
    }

    #[test]
    #[cfg(unix)]
    fn local_file_names_are_encoded_once() {
        let uri = address("/tmp/a b#1.html").unwrap();
        assert_eq!(uri, "file:///tmp/a%20b%231.html");
        assert_eq!(address(&uri).unwrap(), uri);
    }
}
