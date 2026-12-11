// Copying to the clipboard (fix-tui-navigation) through the terminal itself: the OSC 52 escape
// sequence `ESC ] 52 ; c ; <base64 text> BEL` asks the terminal to put the text on the system
// clipboard. No clipboard program is run (nothing outside the safety check ever runs), it works
// over SSH, and terminals that do not support it simply ignore the sequence. Supported by Zed,
// Alacritty, kitty, WezTerm, foot, Windows Terminal, iTerm2, tmux (with set-clipboard) and others.

use std::io::{self, Write};

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard base64 with `=` padding: every 3 bytes become 4 characters of 6 bits each.
pub fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            // A chunk of k bytes fills k + 1 characters; the rest is padding.
            if i <= chunk.len() {
                out.push(BASE64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The escape sequence that puts `text` on the clipboard.
pub fn osc52(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", base64(text.as_bytes()))
}

/// Ask the terminal to copy `text` (written straight to stdout, which is the terminal in an
/// interactive session).
pub fn copy(text: &str) -> io::Result<()> {
    let mut stdout = io::stdout();
    stdout.write_all(osc52(text).as_bytes())?;
    stdout.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_known_values() {
        // RFC 4648 test vectors.
        for (plain, encoded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(plain.as_bytes()), encoded, "{plain}");
        }
        assert_eq!(base64("é\n".as_bytes()), "w6kK");
    }

    #[test]
    fn test_osc52() {
        assert_eq!(osc52("hi"), "\x1b]52;c;aGk=\x07");
    }
}
