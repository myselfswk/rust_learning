//! Lesson 5.3: Essential Standard Traits (`Debug`, `Display`, `PartialEq`, `Default`, `From`/`Into`)
//!
//! Key takeaways:
//! 1. `#[derive(Debug, PartialEq, Eq, Default)]` generates standard trait impls automatically.
//! 2. `std::fmt::Display` cannot be derived—implement it manually for user-facing formatting
//!    (which also unlocks `.to_string()` via `ToString`).
//! 3. `Default::default()` + `..Default::default()` lets callers override only specific fields.
//! 4. Always implement `From<Source> for Target`—Rust automatically provides the reciprocal
//!    `Into<Target> for Source` implementation for free.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub tls_enabled: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: String::from("127.0.0.1"),
            port: 8080,
            tls_enabled: false,
        }
    }
}

impl fmt::Display for ServerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let scheme = if self.tls_enabled { "https" } else { "http" };
        write!(f, "{scheme}://{}:{}", self.host, self.port)
    }
}

/// Tuple struct representing port numbers, convertible from `u16` via `From`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port(pub u16);

impl From<u16> for Port {
    fn from(value: u16) -> Self {
        Self(value)
    }
}

/// Accepts anything convertible `Into<Port>` (both `Port` and `u16`!).
pub fn describe_port(port: impl Into<Port>) -> String {
    let p = port.into();
    format!("Listening on port {}", p.0)
}

pub fn run() {
    println!("\n--- 5.3 Essential Standard Traits ---");

    // 1. `Default` + struct update syntax
    let dev = ServerConfig::default();
    let prod = ServerConfig {
        host: String::from("api.example.com"),
        port: 443,
        tls_enabled: true,
    };
    let custom_port = ServerConfig {
        port: 9000,
        ..Default::default()
    };

    // 2. `Debug` (`{:?}`) vs. `Display` (`{}`)
    println!("Debug: {dev:?}");
    println!("Display dev: {dev}, prod: {prod}, custom: {custom_port}");

    // 3. `PartialEq` comparison
    println!("dev == custom_port? {}", dev == custom_port);

    // 4. `From` and automatic `Into`
    let p_from = Port::from(3000);
    let p_into: Port = 4000.into();
    println!("From: {p_from:?}, Into: {p_into:?}");
    println!("{}", describe_port(8080));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_display_and_uses_default() {
        let cfg = ServerConfig {
            port: 3000,
            ..Default::default()
        };
        assert_eq!(cfg.to_string(), "http://127.0.0.1:3000");

        let tls_cfg = ServerConfig {
            host: String::from("example.com"),
            port: 443,
            tls_enabled: true,
        };
        assert_eq!(tls_cfg.to_string(), "https://example.com:443");
    }

    #[test]
    fn converts_with_from_and_into() {
        assert_eq!(Port::from(80), Port(80));
        assert_eq!(describe_port(443), "Listening on port 443");
        assert_eq!(describe_port(Port(8080)), "Listening on port 8080");
    }
}
