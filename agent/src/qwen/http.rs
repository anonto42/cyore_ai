// Just enough HTTP/1.1 to talk to llama-server on this computer: one POST or GET per
// connection, a JSON body, and a reply that is whole, chunked, or a stream of events.

use std::io::{self, BufRead, BufReader, Read, Write};

/// Send one request. `sink` gets the body as it arrives and returns false to stop reading.
/// Returns the status code.
pub fn request(
    mut stream: impl Read + Write,
    method: &str,
    path: &str,
    key: &str,
    body: &str,
    sink: &mut dyn FnMut(&[u8]) -> bool,
) -> io::Result<u16> {
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: application/json\r\nAuthorization: Bearer {key}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )?;
    stream.flush()?;
    let bad = |what: &str| io::Error::new(io::ErrorKind::InvalidData, what.to_string());
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let status = line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| bad("not an HTTP reply"))?;
    let (mut length, mut chunked) = (None, false);
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Err(bad("the reply ended early"));
        }
        let header = line.trim().to_ascii_lowercase();
        if header.is_empty() {
            break;
        }
        if let Some(n) = header.strip_prefix("content-length:") {
            length = Some(n.trim().parse::<u64>().map_err(|_| bad("bad length"))?);
        } else if header.starts_with("transfer-encoding:") {
            chunked = header.contains("chunked");
        }
    }
    if !chunked {
        copy(&mut reader.take(length.unwrap_or(u64::MAX)), sink)?;
        return Ok(status);
    }
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Err(bad("the reply ended early"));
        }
        let size = line.trim().split(';').next().unwrap_or("");
        let size = u64::from_str_radix(size, 16).map_err(|_| bad("bad chunk"))?;
        if size == 0 || !copy(&mut (&mut reader).take(size), sink)? {
            return Ok(status);
        }
        line.clear();
        reader.read_line(&mut line)?; // the line end after a chunk
    }
}

/// Give everything in `reader` to `sink`; false if the sink stopped it.
fn copy(reader: &mut impl Read, sink: &mut dyn FnMut(&[u8]) -> bool) -> io::Result<bool> {
    let mut buffer = [0; 4096];
    loop {
        match reader.read(&mut buffer)? {
            0 => return Ok(true),
            n if !sink(&buffer[..n]) => return Ok(false),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A connection that answers with fixed bytes.
    struct Fake(io::Cursor<Vec<u8>>);
    impl Read for Fake {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.0.read(b)
        }
    }
    impl Write for Fake {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn get(reply: &str) -> (io::Result<u16>, String) {
        let mut body = Vec::new();
        let status = request(
            Fake(io::Cursor::new(reply.as_bytes().to_vec())),
            "GET",
            "/",
            "",
            "",
            &mut |b| {
                body.extend_from_slice(b);
                true
            },
        );
        (status, String::from_utf8(body).unwrap())
    }

    #[test]
    fn test_whole_and_chunked_replies() {
        let (status, body) = get("HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi and more");
        assert_eq!((status.unwrap(), body.as_str()), (200, "hi"));
        let (status, body) = get(
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n",
        );
        assert_eq!((status.unwrap(), body.as_str()), (200, "abcde"));
    }

    #[test]
    fn test_bad_replies_are_errors_not_panics() {
        for reply in [
            "",
            "nonsense\r\n\r\n",
            "HTTP/1.1 200 OK\r\n",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n",
        ] {
            assert!(get(reply).0.is_err(), "{reply:?}");
        }
    }
}
