//! Lesson 4.4: Custom Error Enums (`Display` & `std::error::Error`)
//!
//! Key takeaways:
//! 1. Production Rust libraries/apps define a custom error `enum` representing every
//!    domain failure mode cleanly.
//! 2. Implementing `std::fmt::Display` provides user-friendly error messages, while
//!    `#[derive(Debug)]` provides developer-facing diagnostics.
//! 3. Implementing `std::error::Error` (and optionally `source()`) integrates your error
//!    type with the Rust ecosystem (`?`, `Box<dyn Error>`, `anyhow`, `thiserror`).
//! 4. Implementing `From<SourceError>` lets `?` convert lower-level errors automatically.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Domain-specific error type for parsing a `"host:port"` configuration string.
#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingDelimiter,
    EmptyHost,
    InvalidPort(ParseIntError),
    ReservedPort(u16),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingDelimiter => write!(f, "expected 'host:port' format"),
            Self::EmptyHost => write!(f, "host cannot be empty"),
            Self::InvalidPort(err) => write!(f, "invalid port number: {err}"),
            Self::ReservedPort(port) => write!(f, "port {port} is reserved (must be >= 1024)"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidPort(err) => Some(err),
            Self::MissingDelimiter | Self::EmptyHost | Self::ReservedPort(_) => None,
        }
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(err: ParseIntError) -> Self {
        Self::InvalidPort(err)
    }
}

/// Parsed server endpoint.
#[derive(Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

/// Parses `"host:port"` into an `Endpoint`, enforcing non-empty host and non-privileged port.
pub fn parse_endpoint(raw: &str) -> Result<Endpoint, ConfigError> {
    let (host, port_str) = raw.split_once(':').ok_or(ConfigError::MissingDelimiter)?;

    let host = host.trim();
    if host.is_empty() {
        return Err(ConfigError::EmptyHost);
    }

    // `?` converts `ParseIntError` -> `ConfigError::InvalidPort` via `From`.
    let port: u16 = port_str.trim().parse()?;
    if port < 1024 {
        return Err(ConfigError::ReservedPort(port));
    }

    Ok(Endpoint {
        host: host.to_string(),
        port,
    })
}

pub fn run() {
    println!("\n--- 4.4 Custom Error Enums (Display & Error) ---");

    let samples = [
        "localhost:8080",
        "localhost",
        ":8080",
        "localhost:notaport",
        "localhost:80",
    ];

    for sample in samples {
        match parse_endpoint(sample) {
            Ok(ep) => println!("Parsed '{sample}' -> {ep:?}"),
            Err(err) => {
                println!("Error for '{sample}': {err}");
                if let Some(cause) = err.source() {
                    println!("  caused by: {cause}");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_endpoint() {
        let ep = parse_endpoint("127.0.0.1:8080").expect("valid endpoint");
        assert_eq!(
            ep,
            Endpoint {
                host: String::from("127.0.0.1"),
                port: 8080,
            }
        );
    }

    #[test]
    fn reports_specific_config_errors() {
        assert_eq!(parse_endpoint("no_colon"), Err(ConfigError::MissingDelimiter));
        assert_eq!(parse_endpoint(":8080"), Err(ConfigError::EmptyHost));
        assert_eq!(parse_endpoint("localhost:80"), Err(ConfigError::ReservedPort(80)));
        assert!(matches!(
            parse_endpoint("localhost:abc"),
            Err(ConfigError::InvalidPort(_))
        ));
    }

    #[test]
    fn exposes_error_source_and_display() {
        let err = parse_endpoint("localhost:abc").unwrap_err();
        assert!(err.source().is_some());
        assert!(err.to_string().contains("invalid port number"));
    }
}
