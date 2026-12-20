// `readtext <file>`: print a text file whole, for the document reader (add-document-reading).
//
// `cat` would do for a text file, but its output is capped like everything shown, and it prints
// a binary file as noise. This reads up to the document cap (runner::DOCUMENT_MAX_BYTES) and
// refuses a file that is not text, by the same test `file` and `grep` use: a NUL byte near the
// start. Invalid UTF-8 becomes � rather than an error (a Latin-1 file still reads).

use super::Output;

/// How far into the file a NUL byte marks it as binary.
const SNIFF_BYTES: usize = 8192;

pub fn run(file: &str, cwd: &std::path::Path) -> Output {
    let path = cwd.join(file);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) => return Output::failed(format!("readtext: {file}: {e}")),
    };
    if bytes[..bytes.len().min(SNIFF_BYTES)].contains(&0) {
        return Output::failed(format!(
            "readtext: {file} is not a text file (it has binary data)"
        ));
    }
    let kept = bytes.len().min(crate::runner::DOCUMENT_MAX_BYTES);
    Output::ok(String::from_utf8_lossy(&bytes[..kept]).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reads_text_and_refuses_binary() {
        let dir = std::env::temp_dir().join(format!("cyore-readtext-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.md"), "# Title\nhello\n").unwrap();
        std::fs::write(dir.join("b.bin"), [1u8, 0, 2, 3]).unwrap();
        let out = run("a.md", &dir);
        assert_eq!((out.code, out.stdout.as_str()), (0, "# Title\nhello\n"));
        let out = run("b.bin", &dir);
        assert_eq!(out.code, 1);
        assert!(out.stderr.contains("not a text file"));
        assert_eq!(run("missing.txt", &dir).code, 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
