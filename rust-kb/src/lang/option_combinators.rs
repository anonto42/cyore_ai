//! title: Working with Option without unwrap
//! ask: how do i avoid unwrap on an option in rust
//! ask: what does option map and and_then do in rust
//! ask: how do i convert an option to a result in rust
//! ask: how do i use the question mark operator with option in rust
//! ask: example of unwrap_or and filter on option rust
//! dev: what is the safe way to get a value out of a maybe-missing value in rust
//! explain: Option<T> is Some(value) or None and replaces null. Combinators transform it without panicking: map changes the inner value, and_then chains a step that may also fail, filter drops values that fail a test, unwrap_or supplies a default, and ok_or turns None into an error. Inside a function returning Option, ? returns None early. unwrap panics on None, so keep it for tests and proven invariants.

// --- answer ---
/// Parses a port: `ok()` turns the Result into an Option, `filter` rejects 0.
pub fn parse_port(text: &str) -> Option<u16> {
    text.trim().parse::<u16>().ok().filter(|&p| p != 0)
}

/// `?` on an Option returns `None` early from this function.
pub fn port_of(addr: &str) -> Option<u16> {
    let (_host, port) = addr.split_once(':')?;
    parse_port(port)
}

/// `map` transforms the inside; `unwrap_or` gives a default.
pub fn port_or_default(addr: &str) -> u16 {
    port_of(addr).unwrap_or(80)
}

/// `and_then` chains steps that may each fail.
pub fn first_port(lines: &[&str]) -> Option<u16> {
    lines.first().and_then(|line| port_of(line))
}

/// `ok_or` turns `None` into an error message.
pub fn require_port(addr: &str) -> Result<u16, String> {
    port_of(addr).ok_or(format!("no port in '{addr}'"))
}

/// Length of the host name, if there is a host.
pub fn host_len(addr: &str) -> Option<usize> {
    addr.split_once(':').map(|(host, _)| host.len())
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_option_combinators() {
        assert_eq!(parse_port(" 8080 "), Some(8080));
        assert_eq!(parse_port("0"), None);
        assert_eq!(port_of("localhost:22"), Some(22));
        assert_eq!(port_of("localhost"), None);
        assert_eq!(port_or_default("x"), 80);
        assert_eq!(first_port(&["a:1", "b:2"]), Some(1));
        assert_eq!(first_port(&[]), None);
        assert_eq!(require_port("a:443"), Ok(443));
        assert!(require_port("a").is_err());
        assert_eq!(host_len("abc:1"), Some(3));
    }
}
