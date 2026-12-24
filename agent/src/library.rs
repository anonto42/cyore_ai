// Documents Cyore has read (add-document-reading): "read ~/Documents/guide.pdf".
//
// The owner downloads books and guides and wants Cyore to use what they say. Cyore's two models
// are frozen in the binary, so reading cannot retrain them (and a few hundred pages would be far
// too little to train on). Instead, like `learn` (a program's manual) and `remember` (notes), a
// document becomes local knowledge:
//   - its text, cleaned and split into sections at its headings, is kept in the library
//     (`library/` next to skills.txt), and questions are answered by quoting the section that
//     fits best ("what does the book say about tar"): quoted, never generated;
//   - the commands it describes become learned forms, under exactly the rules for a manual: a
//     section about one program is rewritten as that program's `--help` text (its syntax as the
//     usage line, its options) and read by `manual::learn_from_help`, and its examples are kept
//     only when every option they use was offered and their explanation says they only read.
//     A document can never add a program Cyore may not learn, nor widen an allowlisted one
//     (`learned_form_problem`), and nothing is saved without a y.
//
// Reading itself is a command like any other, shown and run only after y: `pdftotext` for a
// PDF, `unzip -p` for Word, OpenDocument and EPUB files, the built-in `readtext` for text and
// HTML (safety::check_document). No new crate.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::memory::Memory;
use crate::safety::ARG_SPACE;
use crate::tools::{Decision, Tool, after_prefix, is_word};

/// At most this many documents are kept; reading another past it is refused (forget one first).
pub const MAX_DOCUMENTS: usize = 50;
/// At most this many sections are kept from one document.
const MAX_SECTIONS: usize = 3000;
/// A section longer than this is split, so an answer quotes the part that fits.
const SECTION_MAX_LINES: usize = 60;
/// An answer quotes at most this many lines of its section.
const SHOWN_LINES: usize = 30;

/// One part of a document: its heading and the text under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub title: String,
    pub text: String,
}

/// A document that was read.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// Its file name without the extension: "60 essential Linux commands with syntax & examples".
    pub name: String,
    /// Where it was read from.
    pub source: String,
    /// When (`YYYY-MM-DD`).
    pub read: String,
    pub sections: Vec<Section>,
}

// ---------------------------------------------------------------------------------------------
// Reading: which command prints a file's text, and turning markup into text.

/// What kind of document a file is, by its extension.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Pdf,
    /// A zipped document (.docx, .odt, .epub): its text part is XML or XHTML.
    Zipped,
    Html,
    Text,
}

/// Extensions that are documents even after the plain verb "read" ("read guide.pdf"), where a
/// text file means showing it (`cat`).
/// (`doc` too, to say it cannot be read, rather than show it with `cat`.)
const DOCUMENT_EXTENSIONS: &[&str] = &["pdf", "docx", "odt", "epub", "html", "htm", "doc"];

/// Files that are not text and that no reader here can turn into text.
const UNREADABLE: &[(&str, &str)] = &[
    ("doc", "an old Word file: save it as .docx or PDF first"),
    ("xls", "a spreadsheet"),
    ("xlsx", "a spreadsheet"),
    ("ppt", "a presentation"),
    ("pptx", "a presentation"),
    (
        "png",
        "a picture (reading text in pictures needs OCR, which Cyore does not have)",
    ),
    (
        "jpg",
        "a picture (reading text in pictures needs OCR, which Cyore does not have)",
    ),
    (
        "jpeg",
        "a picture (reading text in pictures needs OCR, which Cyore does not have)",
    ),
    ("zip", "an archive, not a document"),
    ("gz", "a compressed file, not a document"),
    ("mp3", "a sound file"),
    ("mp4", "a video"),
];

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

pub fn kind_of(path: &Path) -> Kind {
    match extension(path).as_str() {
        "pdf" => Kind::Pdf,
        "docx" | "odt" | "epub" => Kind::Zipped,
        "html" | "htm" | "xhtml" => Kind::Html,
        _ => Kind::Text,
    }
}

/// Why `path` cannot be read as a document, if it cannot.
pub fn unreadable(path: &Path) -> Option<String> {
    let ext = extension(path);
    UNREADABLE
        .iter()
        .find(|(e, _)| *e == ext)
        .map(|(_, why)| why.to_string())
}

/// The command that prints the text of `path` (an absolute path). A space inside the path is
/// `ARG_SPACE`, so it stays one argument (quoting.rs).
pub fn reader_command(path: &Path) -> String {
    let file = path.to_string_lossy().replace(' ', &ARG_SPACE.to_string());
    match kind_of(path) {
        Kind::Pdf => format!("pdftotext -enc UTF-8 {file} -"),
        Kind::Zipped => {
            let ext = extension(path);
            let part = crate::safety::DOCUMENT_PARTS
                .iter()
                .find(|(e, _)| *e == ext)
                .map_or("", |(_, p)| p);
            format!("unzip -p {file} {part}")
        }
        Kind::Html | Kind::Text => format!("readtext {file}"),
    }
}

/// What to install when a reader program is missing.
pub fn reader_package(path: &Path) -> Option<&'static str> {
    match kind_of(path) {
        Kind::Pdf => {
            Some("pdftotext (in the poppler-utils package: sudo apt install poppler-utils)")
        }
        Kind::Zipped => Some("unzip (sudo apt install unzip)"),
        _ => None,
    }
}

/// The plain text of a reader's output: markup (Word's XML, OpenDocument's, HTML) becomes lines,
/// with headings marked `# ` so `sections` finds them.
pub fn to_text(path: &Path, raw: &str) -> String {
    match kind_of(path) {
        Kind::Zipped | Kind::Html => markup_to_text(raw),
        Kind::Pdf | Kind::Text => raw.to_string(),
    }
}

/// Markup to text, without a parser: a paragraph, line break or heading ends a line; a heading
/// (HTML `<h1>`–`<h6>`, Word's `Heading` paragraph style, OpenDocument's `<text:h>`) starts with
/// `# `; scripts and styles are dropped; entities are decoded.
pub fn markup_to_text(markup: &str) -> String {
    let mut out = String::new();
    let mut rest = markup;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('>') else {
            break;
        };
        let tag = &rest[open + 1..open + close];
        rest = &rest[open + close + 1..];
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        // Whatever is inside a script or style is not text.
        if !tag.starts_with('/') && (name == "script" || name == "style") {
            let end = format!("</{name}");
            match rest.to_ascii_lowercase().find(&end) {
                Some(at) => rest = &rest[at..],
                None => break,
            }
            continue;
        }
        let heading = matches!(
            name.as_str(),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "text:h"
        ) || (name == "w:pstyle" && tag.contains("Heading"));
        let ends_line = matches!(
            name.as_str(),
            "p" | "div"
                | "br"
                | "li"
                | "tr"
                | "title"
                | "w:p"
                | "w:br"
                | "text:p"
                | "text:line-break"
        ) || heading;
        if tag.starts_with('/') {
            if ends_line {
                out.push('\n');
            }
        } else if heading {
            // Word marks a heading inside its paragraph, after the paragraph began.
            out.push_str("\n# ");
        } else if name == "w:tab" || name == "text:tab" {
            out.push('\t');
        } else if ends_line && (name == "br" || name == "w:br" || name == "text:line-break") {
            out.push('\n');
        }
    }
    out.push_str(rest);
    let text = decode_entities(&out);
    // A heading marker followed by nothing (an empty Word heading) is no heading.
    text.lines()
        .map(str::trim_end)
        .filter(|l| l.trim() != "#")
        .collect::<Vec<_>>()
        .join("\n")
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find(';').filter(|e| *e <= 10);
        let decoded = end.and_then(|e| {
            let entity = &rest[1..e];
            let c = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                _ => entity
                    .strip_prefix("#x")
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                    .and_then(char::from_u32),
            };
            c.map(|c| (c, e))
        });
        match decoded {
            Some((c, e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------------------------
// Cleaning and sections.

/// A line as it is compared across pages: digits are all one ("Page 3 of 41" is the same on
/// every page), spaces collapsed.
fn normal(line: &str) -> String {
    line.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .map(|c| if c.is_ascii_digit() { '#' } else { c })
        .collect()
}

/// Remove what a PDF repeats on its pages (pdftotext separates pages with a form feed): a line
/// found on at least half of the pages is a header, a footer, a page number or a button of the
/// web page it was printed from ("Skip to content"), not text. A label ending in `:` is kept
/// ("Example:" starts many sections). Runs of blank lines become one.
pub fn clean(text: &str) -> String {
    let pages: Vec<&str> = text.split('\x0c').collect();
    let filled = pages.iter().filter(|p| !p.trim().is_empty()).count();
    let mut on_pages: BTreeMap<String, usize> = BTreeMap::new();
    if filled >= 3 {
        for page in &pages {
            let lines: BTreeSet<String> =
                page.lines().map(normal).filter(|l| !l.is_empty()).collect();
            for line in lines {
                *on_pages.entry(line).or_default() += 1;
            }
        }
    }
    let clutter = |line: &str| {
        let n = normal(line);
        !n.ends_with(':') && on_pages.get(&n).is_some_and(|&c| c >= 3 && c * 2 >= filled)
    };
    let mut out: Vec<&str> = Vec::new();
    for page in &pages {
        for line in page.lines() {
            let line = line.trim_end();
            if clutter(line) {
                continue;
            }
            if line.trim().is_empty() && out.last().is_none_or(|l| l.trim().is_empty()) {
                continue;
            }
            out.push(line);
        }
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// The heading a line is, if it is one: a Markdown heading (`## Networking`), a numbered one
/// (`12. tar command`, `3.2 Pipes`: a dot in the number, at most 6 words, not a sentence; "18 min
/// read" is not one, nor a list item "6. Network commands that configure connections …"),
/// `Chapter 3 …`, or a short
/// line in capitals (`NETWORKING BASICS`).
pub fn heading(line: &str) -> Option<String> {
    let t = line.trim();
    if t.is_empty() || t.chars().count() > 80 {
        return None;
    }
    if t.starts_with('#') {
        let title = t.trim_start_matches('#').trim();
        return (!title.is_empty()).then(|| title.to_string());
    }
    let sentence = t.ends_with(['.', ',', ';', ':', '?', '!']);
    let (first, rest) = t.split_once(char::is_whitespace).unwrap_or((t, ""));
    let rest = rest.trim();
    let number = first.contains('.')
        && first
            .trim_end_matches('.')
            .split('.')
            .all(|p| !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit()));
    let words = rest.split_whitespace().count();
    if number
        && (1..=6).contains(&words)
        && !sentence
        && rest.chars().next().is_some_and(char::is_alphabetic)
    {
        return Some(t.to_string());
    }
    if first.eq_ignore_ascii_case("chapter") && !sentence && words <= 10 {
        return Some(t.to_string());
    }
    let letters: Vec<char> = t.chars().filter(|c| c.is_alphabetic()).collect();
    let capitals = letters.len() >= 4
        && letters.iter().all(|c| c.is_uppercase())
        && t.split_whitespace().count() <= 6
        && t.chars()
            .all(|c| c.is_alphabetic() || c.is_whitespace() || matches!(c, '-' | '&' | '\''));
    capitals.then(|| t.to_string())
}

/// Split a document's text into sections at its headings. Text before the first heading is
/// under `first`. A heading that comes again later is a line of a table of contents the first
/// time: only its last occurrence is a heading (the table stays text of the section it is in).
/// A heading with nothing under it is dropped; a long section is split at a blank line.
pub fn sections(text: &str, first: &str) -> Vec<Section> {
    let lines: Vec<&str> = text.lines().collect();
    let mut last: BTreeMap<String, usize> = BTreeMap::new();
    for (i, line) in lines.iter().enumerate() {
        if let Some(title) = heading(line) {
            last.insert(title.to_lowercase(), i);
        }
    }
    let mut found: Vec<(String, Vec<&str>)> = vec![(first.to_string(), Vec::new())];
    for (i, line) in lines.iter().enumerate() {
        match heading(line).filter(|t| last.get(&t.to_lowercase()) == Some(&i)) {
            Some(title) => found.push((title, Vec::new())),
            None => found.last_mut().unwrap().1.push(line),
        }
    }
    let mut merged: Vec<(String, Vec<&str>)> = Vec::new();
    for (title, mut lines) in found {
        while lines.first().is_some_and(|l| l.trim().is_empty()) {
            lines.remove(0);
        }
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        if lines.is_empty() {
            continue;
        }
        match merged
            .iter_mut()
            .find(|(t, _)| t.eq_ignore_ascii_case(&title))
        {
            Some((_, kept)) => {
                kept.push("");
                kept.extend(lines);
            }
            None => merged.push((title, lines)),
        }
    }
    let mut out = Vec::new();
    for (title, lines) in merged {
        let mut part: Vec<&str> = Vec::new();
        let mut parts = 0;
        for line in lines {
            if part.len() >= SECTION_MAX_LINES && line.trim().is_empty() {
                parts += 1;
                out.push(Section {
                    title: part_title(&title, parts),
                    text: part.join("\n"),
                });
                part.clear();
                continue;
            }
            part.push(line);
        }
        if !part.is_empty() {
            let title = if parts == 0 {
                title.clone()
            } else {
                part_title(&title, parts + 1)
            };
            out.push(Section {
                title,
                text: part.join("\n"),
            });
        }
        if out.len() >= MAX_SECTIONS {
            out.truncate(MAX_SECTIONS);
            break;
        }
    }
    out
}

fn part_title(title: &str, n: usize) -> String {
    if n == 1 {
        title.to_string()
    } else {
        format!("{title} (part {n})")
    }
}

// ---------------------------------------------------------------------------------------------
// The library: documents kept on disk, one file each.

pub struct Library {
    docs: Vec<Document>,
    /// Where documents are saved; `None` keeps them in memory only (tests, no home directory).
    dir: Option<PathBuf>,
    /// False in a dry run: kept for the session, never written.
    save: bool,
}

pub type SharedLibrary = Rc<RefCell<Library>>;

/// A file name for a document: lowercase letters, digits and `-`.
fn slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug: String = slug.trim_end_matches('-').chars().take(60).collect();
    if slug.is_empty() {
        "document".to_string()
    } else {
        slug
    }
}

/// A document as saved: `# name`, `source:` and `read:` lines, then each section as `## title`
/// and its text. A text line that itself starts with `## ` gets a leading space, so it is never
/// read back as a heading.
pub fn render(doc: &Document) -> String {
    let mut out = format!(
        "# {}\nsource: {}\nread: {}\n",
        doc.name, doc.source, doc.read
    );
    for s in &doc.sections {
        out.push_str(&format!("\n## {}\n", s.title));
        for line in s.text.lines() {
            if line.starts_with("## ") {
                out.push(' ');
            }
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

pub fn parse(text: &str) -> Option<Document> {
    let mut lines = text.lines();
    let name = lines.next()?.strip_prefix("# ")?.to_string();
    let mut doc = Document {
        name,
        source: String::new(),
        read: String::new(),
        sections: Vec::new(),
    };
    let mut current: Option<(String, Vec<&str>)> = None;
    let finish = |current: Option<(String, Vec<&str>)>, doc: &mut Document| {
        if let Some((title, mut body)) = current {
            while body.last().is_some_and(|l| l.trim().is_empty()) {
                body.pop();
            }
            doc.sections.push(Section {
                title,
                text: body.join("\n"),
            });
        }
    };
    for line in lines {
        if let Some(title) = line.strip_prefix("## ") {
            finish(current.take(), &mut doc);
            current = Some((title.to_string(), Vec::new()));
        } else if let Some((_, body)) = current.as_mut() {
            body.push(line);
        } else if let Some(source) = line.strip_prefix("source: ") {
            doc.source = source.to_string();
        } else if let Some(read) = line.strip_prefix("read: ") {
            doc.read = read.to_string();
        }
    }
    finish(current, &mut doc);
    Some(doc)
}

impl Library {
    /// The documents saved in `dir` (each `*.md` file), oldest name first.
    pub fn load(dir: Option<PathBuf>, save: bool) -> Self {
        let mut docs = Vec::new();
        if let Some(entries) = dir.as_ref().and_then(|d| fs::read_dir(d).ok()) {
            let mut files: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|e| e == "md"))
                .collect();
            files.sort();
            for file in files.into_iter().take(MAX_DOCUMENTS) {
                if let Some(doc) = fs::read_to_string(&file).ok().and_then(|t| parse(&t)) {
                    docs.push(doc);
                }
            }
        }
        Library { docs, dir, save }
    }

    /// Documents that are only searched, never saved (the built-in references, knowledge.rs).
    pub fn of(docs: Vec<Document>) -> Self {
        Library {
            docs,
            dir: None,
            save: false,
        }
    }

    pub fn docs(&self) -> &[Document] {
        &self.docs
    }

    pub fn saves(&self) -> bool {
        self.save && self.dir.is_some()
    }

    /// Keep `doc`, replacing one read from the same file or with the same name.
    pub fn add(&mut self, doc: Document) -> Result<(), String> {
        let at = self
            .docs
            .iter()
            .position(|d| d.source == doc.source || d.name == doc.name);
        if at.is_none() && self.docs.len() >= MAX_DOCUMENTS {
            return Err(format!(
                "I keep at most {MAX_DOCUMENTS} documents: `library forget <name>` one first"
            ));
        }
        let written = self.write(&doc);
        match at {
            Some(i) => {
                // A different name (renamed file) leaves the old file behind: remove it.
                if self.docs[i].name != doc.name {
                    self.delete_file(&self.docs[i].name.clone());
                }
                self.docs[i] = doc;
            }
            None => self.docs.push(doc),
        }
        written
    }

    fn write(&self, doc: &Document) -> Result<(), String> {
        let (Some(dir), true) = (&self.dir, self.save) else {
            return Ok(());
        };
        fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        let file = dir.join(format!("{}.md", slug(&doc.name)));
        let tmp = file.with_extension("md.tmp");
        fs::write(&tmp, render(doc))
            .and_then(|_| fs::rename(&tmp, &file))
            .map_err(|e| format!("could not save {}: {e}", file.display()))
    }

    fn delete_file(&self, name: &str) {
        if let (Some(dir), true) = (&self.dir, self.save) {
            let _ = fs::remove_file(dir.join(format!("{}.md", slug(name))));
        }
    }

    /// Forget the one document whose name contains `query`: its name, or why not.
    pub fn forget(&mut self, query: &str) -> Result<String, String> {
        let matches = self.matching(query);
        match matches.as_slice() {
            [i] => {
                let doc = self.docs.remove(*i);
                self.delete_file(&doc.name);
                Ok(doc.name)
            }
            [] => Err(format!("I have read no document named like \"{query}\"")),
            _ => Err(format!(
                "\"{query}\" names {} documents; say more of the name",
                matches.len()
            )),
        }
    }

    /// The documents whose name contains every word of `query` (case ignored).
    fn matching(&self, query: &str) -> Vec<usize> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        (0..self.docs.len())
            .filter(|&i| {
                let name = self.docs[i].name.to_lowercase();
                !words.is_empty() && words.iter().all(|w| name.contains(w.as_str()))
            })
            .collect()
    }

    /// The sections that fit `query` best, best first (in `only`, if given).
    pub fn search(&self, query: &str, only: Option<usize>) -> Vec<Hit> {
        let wanted = terms(query);
        if wanted.is_empty() {
            return Vec::new();
        }
        // Each section's words, once: its heading's and its text's.
        let mut all: Vec<(usize, usize, BTreeSet<String>, BTreeSet<String>)> = Vec::new();
        for (d, doc) in self.docs.iter().enumerate() {
            if only.is_some_and(|o| o != d) {
                continue;
            }
            for (s, section) in doc.sections.iter().enumerate() {
                let title: BTreeSet<String> = terms(&section.title).into_iter().collect();
                let text: BTreeSet<String> = terms(&section.text).into_iter().collect();
                all.push((d, s, title, text));
            }
        }
        // A word found in few sections tells more than one found in most (inverse document
        // frequency, the classic search weight).
        let n = all.len() as f32;
        let weight = |w: &String| {
            let df = all
                .iter()
                .filter(|(_, _, t, x)| t.contains(w) || x.contains(w))
                .count() as f32;
            if df == 0.0 { 0.0 } else { (1.0 + n / df).ln() }
        };
        let weights: Vec<(String, f32)> = wanted
            .iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|w| (w.clone(), weight(w)))
            .collect();
        // A long section has many words, so it matches many questions a little: a word found in
        // it counts less the longer it is than the average (the length part of BM25, the usual
        // search ranking). "check disk space" is the df section, not the cheat sheet that also
        // says "disk space" among sixty other lines.
        let average = all.iter().map(|(_, _, _, x)| x.len()).sum::<usize>() as f32 / n.max(1.0);
        let mut hits: Vec<Hit> = all
            .iter()
            .filter_map(|(d, s, title, text)| {
                // Only longer sections count less: a two-word one ("Vim tips") is no better.
                let length = (1.0 / (0.25 + 0.75 * text.len() as f32 / average.max(1.0))).min(1.0);
                let mut hit = Hit {
                    doc: *d,
                    section: *s,
                    score: 0.0,
                    matched: 0,
                    in_title: 0,
                };
                for (w, weight) in &weights {
                    if title.contains(w) {
                        hit.score += 3.0 * weight;
                        hit.matched += 1;
                        hit.in_title += 1;
                    } else if text.contains(w) {
                        hit.score += weight * length;
                        hit.matched += 1;
                    }
                }
                // A section with more of the question's words fits it better than one that has
                // a single rare word many times over (the "coordination" factor).
                hit.score *= hit.matched as f32 / weights.len() as f32;
                (hit.matched > 0).then_some(hit)
            })
            .collect();
        hits.sort_by(|a, b| b.score.total_cmp(&a.score));
        hits
    }
}

/// A section that fits a question.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub doc: usize,
    pub section: usize,
    pub score: f32,
    /// How many of the question's words it has.
    pub matched: usize,
    /// How many of them are in its heading.
    pub in_title: usize,
}

/// Words of a question that say nothing about its topic.
const QUESTION_WORDS: &[&str] = &[
    "book",
    "books",
    "document",
    "documents",
    "pdf",
    "doc",
    "docs",
    "guide",
    "library",
    "say",
    "says",
    "said",
    "tell",
    "according",
    "how",
    "use",
    "using",
    "command",
    "commands",
    "can",
    "do",
    "does",
    "i",
    "me",
    "my",
    "which",
    "what",
    "way",
    "linux",
    "terminal",
];

/// The words of `text` that are searched for: content words, stemmed.
pub(crate) fn terms(text: &str) -> Vec<String> {
    crate::device::content_words(text)
        .into_iter()
        .filter(|w| !QUESTION_WORDS.contains(&w.as_str()))
        .map(|w| crate::skills::stem(&w))
        .filter(|w| !w.is_empty())
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Commands a section describes.

/// What a section says about one program: its `--help`-style text (built from the section's
/// syntax line and option list) and its examples with what they do.
#[derive(Debug, Clone, PartialEq)]
pub struct Described {
    pub program: String,
    /// What the section says the program does: its first sentence ("The du command shows how
    /// much space files use.").
    pub description: String,
    pub help: String,
    pub examples: Vec<(String, String)>,
}

/// The program a section is about: the word before "command" in its heading (`12. tar
/// command`), or the first word of its syntax line.
fn section_program(section: &Section) -> Option<String> {
    let clean = |w: &str| {
        w.trim_matches(|c: char| !c.is_ascii_alphanumeric())
            .to_ascii_lowercase()
    };
    let from_syntax = syntax_line(&section.text).and_then(|l| {
        l.split_whitespace()
            .next()
            .map(clean)
            .filter(|w| dataset::learned::is_tool_name(w))
    });
    let words: Vec<String> = section.title.split_whitespace().map(clean).collect();
    let from_title = words
        .iter()
        .position(|w| w == "command" || w == "commands")
        .filter(|&i| i > 0)
        .map(|i| words[i - 1].clone())
        .filter(|w| dataset::learned::is_tool_name(w) && !w.bytes().all(|b| b.is_ascii_digit()));
    from_syntax.or(from_title)
}

/// The line after a `Syntax:` or `Usage:` label (or on it).
fn syntax_line(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        let lower = t.to_ascii_lowercase();
        let Some(rest) = lower
            .strip_prefix("syntax:")
            .or_else(|| lower.strip_prefix("usage:"))
        else {
            continue;
        };
        if !rest.trim().is_empty() {
            return Some(t[t.len() - rest.len()..].trim().to_string());
        }
        return lines[i + 1..]
            .iter()
            .map(|l| l.trim())
            .find(|l| !l.is_empty())
            .map(String::from);
    }
    None
}

/// Value names a manual would use, for the ones a book writes: the first part with a known
/// meaning (`directory_or_path` → `directory`, `hostname_or_ip` → `hostname`, `tar_file_name` →
/// `file`), and a search's `keyword` or `term` is a `pattern`. Other words are kept.
fn usage_names(usage: &str) -> String {
    const KNOWN: &[&str] = &[
        "file",
        "filename",
        "path",
        "dir",
        "directory",
        "folder",
        "pattern",
        "regex",
        "host",
        "hostname",
        "destination",
        "target",
        "url",
        "text",
        "string",
        "number",
        "count",
    ];
    usage
        .split_whitespace()
        .map(|word| {
            let core: String = word
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if core.starts_with('-') || core.is_empty() {
                return word.to_string();
            }
            let lower = core.to_ascii_lowercase();
            let parts: Vec<&str> = lower.split(['_', '-']).collect();
            let name = parts
                .iter()
                .map(|p| p.trim_end_matches(|c: char| c.is_ascii_digit()))
                .find_map(|p| match p {
                    "keyword" | "keywords" | "term" | "terms" => Some("pattern"),
                    "ip" | "address" => Some("host"),
                    p => KNOWN.contains(&p).then_some(p),
                });
            // A single known word keeps its number (`file1`): only a compound or another word
            // is renamed.
            let plain = lower.trim_end_matches(|c: char| c.is_ascii_digit());
            match name {
                Some(name) if parts.len() > 1 || name != plain => word.replacen(&core, name, 1),
                _ => word.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// An option line of a list: `• -a → shows hidden files`, `-n: sorts numerically`,
/// `--all  show all`. Returns the option (`-a`, `-a, --all`) and what it does. An option given
/// for another program (`-l (unzip) → …`) or with a value in the line (`-type d → …`) is not
/// taken.
fn option_line(line: &str) -> Option<(String, String)> {
    let t = line
        .trim()
        .trim_start_matches(['•', '●', '▪', '◦', '*', '·', '‣'])
        .trim();
    if !t.starts_with('-') || t.starts_with("- ") {
        return None;
    }
    let (head, what) = ["→", "->", " – ", " — ", ": "]
        .iter()
        .filter_map(|sep| t.split_once(sep))
        .min_by_key(|(head, _)| head.len())
        .or_else(|| t.split_once("  "))?;
    let head = head.trim().trim_end_matches(':');
    let what = what.trim();
    if what.is_empty() || head.contains('(') {
        return None;
    }
    let flags: Vec<&str> = head.split(", ").map(str::trim).collect();
    let flag = |f: &str| {
        let body = f.trim_start_matches('-');
        (f.starts_with('-') && !body.is_empty() && body.len() < f.len())
            && body.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            && (f.starts_with("--") || body.chars().count() == 1 || f.len() <= 3)
    };
    flags
        .iter()
        .all(|f| flag(f))
        .then(|| (flags.join(", "), what.to_string()))
}

/// Is `line` a command of `program` (`tar -czf a.tar.gz dir`, `$ du -sh .`)? The command,
/// without a prompt.
fn command_line(program: &str, line: &str) -> Option<String> {
    let t = line.trim().trim_start_matches("$ ").trim();
    let first = t.split_whitespace().next()?;
    (first == program && !t.ends_with('.') && t.split_whitespace().count() <= 12)
        .then(|| t.to_string())
}

/// What a section says about one program, if it is about one.
pub fn described(section: &Section) -> Option<Described> {
    let program = section_program(section)?;
    let usage = syntax_line(&section.text)
        .filter(|l| l.split_whitespace().next() == Some(program.as_str()))
        .unwrap_or_else(|| program.clone());
    let mut help = format!("Usage: {}\n\nOptions:\n", usage_names(&usage));
    let mut options = 0;
    for line in section.text.lines() {
        if let Some((flag, what)) = option_line(line) {
            help.push_str(&format!("  {flag}  {what}\n"));
            options += 1;
        }
    }
    // Examples: the commands after an "Example:" label, each with the sentence after it.
    let lines: Vec<&str> = section.text.lines().collect();
    let mut examples = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let label = lines[i].trim().to_ascii_lowercase();
        let after_label = label.starts_with("example") || label.starts_with("for example");
        let prompt = lines[i].trim().starts_with("$ ");
        if !after_label && !prompt {
            i += 1;
            continue;
        }
        // The commands: on the label's line after `:`, or on the next lines.
        let mut commands = Vec::new();
        if prompt {
            commands.extend(command_line(&program, lines[i]));
        } else if let Some((_, rest)) = lines[i].split_once(':') {
            commands.extend(command_line(&program, rest));
        }
        let mut j = i + 1;
        while j < lines.len() {
            let t = lines[j].trim();
            if t.is_empty() && commands.is_empty() {
                j += 1;
                continue;
            }
            match command_line(&program, t) {
                Some(c) => commands.push(c),
                None => break,
            }
            j += 1;
        }
        // What they do: the first sentence of the prose after them.
        let mut prose = Vec::new();
        while j < lines.len() && prose.len() < 4 {
            let t = lines[j].trim();
            if t.is_empty() {
                if prose.is_empty() {
                    j += 1;
                    continue;
                }
                break;
            }
            if heading(t).is_some() || t.ends_with(':') || command_line(&program, t).is_some() {
                break;
            }
            prose.push(t);
            j += 1;
        }
        let explanation = first_sentence(&prose.join(" "));
        for c in commands {
            examples.push((c, explanation.clone()));
        }
        i = j.max(i + 1);
    }
    // The first sentence, before the syntax.
    let intro: Vec<&str> = section
        .text
        .lines()
        .map(str::trim)
        .skip_while(|l| l.is_empty())
        .take_while(|l| !l.is_empty() && !l.ends_with(':') && syntax_line(l).is_none())
        .collect();
    let description = first_sentence(&intro.join(" "));
    (options > 0 || !examples.is_empty()).then_some(Described {
        program,
        description,
        help,
        examples,
    })
}

fn first_sentence(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match text.find(". ") {
        Some(at) => text[..=at].to_string(),
        None => text,
    }
}

/// File name endings that make a word a file, not a host (`archive.tar.gz`, not `example.com`).
const FILE_ENDINGS: &[&str] = &[
    "txt", "md", "log", "tar", "gz", "tgz", "bz2", "xz", "zip", "pdf", "csv", "json", "conf",
    "cfg", "ini", "sh", "py", "rs", "c", "h", "html", "xml", "yml", "yaml", "bak", "iso", "deb",
    "rpm", "jpg", "png", "doc", "docx", "odt", "epub", "img", "so", "o", "out", "list", "old",
];

/// An example's arguments with its values as places (`du -sh /var/log` → `-sh {file}`): a path
/// or file name is `{file}` (then `{file2}`), digits `{count}`, a web address `{url}`, a host
/// `{host}`. `None` for an example Cyore should not generalise: a remote path (`user@host:dir`),
/// a quoted or wildcard value, shell syntax.
fn generalise(args: &[&str]) -> Option<String> {
    let mut out = Vec::new();
    let (mut files, mut counts, mut urls, mut hosts) = (0, 0, 0, 0);
    let numbered = |name: &str, n: usize| {
        if n == 1 {
            format!("{{{name}}}")
        } else {
            format!("{{{name}{n}}}")
        }
    };
    for &a in args {
        if a.starts_with('-') {
            if !a
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '=')
            {
                return None;
            }
            out.push(a.to_string());
        } else if a.starts_with("http://") || a.starts_with("https://") {
            urls += 1;
            out.push(numbered("url", urls));
        } else if a.bytes().all(|b| b.is_ascii_digit()) {
            counts += 1;
            out.push(numbered("count", counts));
        } else if a.contains([
            '@', ':', '*', '?', '"', '\'', '$', '`', '|', '&', ';', '<', '>',
        ]) {
            return None;
        } else if a.contains(['/', '~'])
            || a.rsplit_once('.')
                .is_some_and(|(_, e)| FILE_ENDINGS.contains(&e.to_ascii_lowercase().as_str()))
        {
            files += 1;
            out.push(numbered("file", files));
        } else if a.contains('.') {
            hosts += 1;
            out.push(numbered("host", hosts));
        } else if a
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            out.push(a.to_string()); // a fixed word (`status`, `A`)
        } else {
            return None;
        }
    }
    Some(out.join(" "))
}

/// Words that make a document's line about a command one Cyore does not learn from it, on top
/// of the manual's risky actions: a book says less than a manual (no NAME line, no value names),
/// so its commands must say plainly that they only read. Downloads save files, `history -c`
/// clears, `ln -f` overwrites, rsync and scp copy, top and htop need a terminal.
const DOCUMENT_RISKY: &[&str] = &[
    "save",
    "saves",
    "saved",
    "saving",
    "clear",
    "clears",
    "overwrite",
    "overwrites",
    "overwriting",
    "force",
    "forces",
    "download",
    "downloads",
    "downloading",
    "synchronize",
    "synchronizes",
    "sync",
    "syncs",
    "links",
    "uploads",
    "transfer",
    "transfers",
    "copy",
    "copies",
    "terminate",
    "terminates",
    "stop",
    "stops",
    "restart",
    "restarts",
    "start",
    "starts",
    "enable",
    "enables",
    "disable",
    "disables",
    "append",
    "appends",
    "interactive",
    "real-time",
    "realtime",
    "monitor",
    "monitors",
    "edit",
    "edits",
    "opens",
    "open",
    "extract",
    "extracts",
    "change",
    "changes",
    "creation",
    "creating",
    "deletion",
];

/// Verbs that also say a command only reads, in a document's plain words ("The traceroute
/// command tracks the path packets take"), on top of the manual's (`manual::reads_only`).
const DOCUMENT_READ_VERBS: &[&str] = &[
    "tracks", "traces", "checks", "finds", "locates", "queries", "tests", "measures", "inspects",
    "examines",
];

/// Words that say an option takes a value the document does not show (`-u → shows processes
/// for a specific user`, `-m → sets the maximum number of hops`).
const VALUE_HINTS: &[&str] = &[
    "specific",
    "specifies",
    "specify",
    "specified",
    "custom",
    "number",
    "given",
    "particular",
    "interval",
    "delay",
    "timeout",
    "maximum",
    "minimum",
    "limit",
    "port",
    "named",
    "pattern",
    "field",
    "fields",
    "delimiter",
    "format",
    "user",
    "users",
    "pid",
    "size",
];

fn words_of(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// A document line says its command only reads: a reading verb first (manual.rs), nothing
/// risky anywhere in it.
fn says_it_reads(text: &str) -> bool {
    let words = words_of(text);
    let reading_verb = crate::manual::reads_only(text)
        || words
            .first()
            .is_some_and(|w| DOCUMENT_READ_VERBS.contains(&w.as_str()));
    reading_verb && !words.iter().any(|w| DOCUMENT_RISKY.contains(&w.as_str()))
}

/// What the program does, read from the section's first sentence: "The du command shows how much
/// space files use." → "shows how much space files use."
fn program_reads(d: &Described) -> bool {
    let lower = d.description.to_ascii_lowercase();
    let program = d.program.as_str();
    let rest = [
        format!("the {program} command "),
        format!("the {program} commands "),
        format!("{program} "),
    ]
    .iter()
    .find_map(|p| lower.strip_prefix(p.as_str()))
    .map(String::from)
    .unwrap_or(lower);
    says_it_reads(&rest)
}

/// The forms a section offers, by the rules for a program's `--help` (manual.rs), made stricter
/// for a document: nothing at all unless the section says the program only reads; an option only
/// when its line starts with a reading verb and names no value; an example only when every option
/// it uses is listed with nothing risky, and its explanation says it only reads. Not `--help` and
/// `--version`, which the document did not give.
pub fn forms_of(d: &Described) -> crate::manual::Learned {
    let mut learned = crate::manual::learn_from_help(&d.program, &d.help);
    if !program_reads(d) {
        learned
            .skipped
            .extend(learned.forms.drain(..).map(|f| f.sub));
        return learned;
    }
    learned.forms.retain(|f| {
        if f.sub == "--help" || f.sub == "--version" {
            return false;
        }
        if !f.sub.starts_with('-') {
            return true; // the program's own form, from its syntax line
        }
        // An option of a program that reads changes how it reads ("ignores case", "sorts
        // numerically"): it needs no reading verb of its own, only nothing risky and no value.
        !words_of(&f.summary)
            .iter()
            .any(|w| DOCUMENT_RISKY.contains(&w.as_str()) || VALUE_HINTS.contains(&w.as_str()))
    });
    // The options the section lists, with what they do (`-a` and `--all` alike).
    let mut listed: BTreeMap<String, String> = BTreeMap::new();
    for line in d
        .help
        .lines()
        .skip_while(|l| !l.starts_with("Options:"))
        .skip(1)
    {
        if let Some((flags, what)) = line.trim().split_once("  ") {
            for flag in flags.split(", ") {
                listed.insert(flag.trim().to_string(), what.trim().to_string());
            }
        }
    }
    let option_ok = |flag: &str| {
        listed.get(flag).is_some_and(|what| {
            !words_of(what)
                .iter()
                .any(|w| DOCUMENT_RISKY.contains(&w.as_str()))
        })
    };
    for (command, explanation) in &d.examples {
        let words: Vec<&str> = command.split_whitespace().skip(1).collect();
        let options_ok = words.iter().filter(|w| w.starts_with('-')).all(|w| {
            if w.starts_with("--") || w.len() <= 2 {
                option_ok(w)
            } else {
                // Short options run together: `-sh` is `-s` and `-h`.
                w[1..].chars().all(|c| option_ok(&format!("-{c}")))
            }
        });
        if !options_ok || !says_it_reads(explanation) {
            continue;
        }
        let Some(args) = generalise(&words) else {
            continue;
        };
        // Phrased with what it does, and its places so they can be filled in.
        let Some(phrase) = crate::skills::described(&d.program, explanation) else {
            continue;
        };
        let places: Vec<&str> = args
            .split_whitespace()
            .filter(|a| a.starts_with('{'))
            .collect();
        let what = phrase
            .strip_prefix(&format!("{} ", d.program))
            .unwrap_or(&phrase);
        let words = if places.is_empty() {
            what.to_string()
        } else {
            format!("{what} {}", places.join(" "))
        };
        if learned.forms.iter().any(|f| f.args == args) {
            continue;
        }
        learned.forms.push(crate::manual::Found {
            sub: args.clone(),
            words,
            args,
            alias: None,
            summary: explanation.clone(),
        });
    }
    learned
}

// ---------------------------------------------------------------------------------------------
// Tools: `read <file>`, and asking the library.

/// Words after the file that only say to keep it ("read guide.pdf and remember it").
const KEEP_IT: &[&str] = &[
    " and remember it",
    " and learn it",
    " and learn from it",
    " and keep it",
    " and study it",
    " fully",
    " completely",
    " in full",
    " full",
    " all of it",
];

/// The file a request asks to read, as typed: "read guide.pdf", "learn from notes/linux.md",
/// "study ~/books/x.epub", "read the book ~/a.pdf". After the plain verb "read" only a document
/// counts ("read notes.txt" shows the file); "learn from" and "study" take any file.
pub fn read_target(step: &str) -> Option<String> {
    let t = step.trim().trim_end_matches(['.', '!']);
    let lower = t.to_ascii_lowercase();
    let mut any_file = true;
    let mut rest = None;
    for verb in [
        "learn from ",
        "learn everything from ",
        "learn all from ",
        "study ",
        "read and learn ",
        "read and remember ",
    ] {
        if lower.starts_with(verb) {
            rest = Some(&t[verb.len()..]);
            break;
        }
    }
    if rest.is_none() && lower.starts_with("read ") {
        rest = Some(&t[5..]);
        any_file = false;
    }
    let mut rest = rest?.trim();
    for article in [
        "the book ",
        "the document ",
        "the pdf ",
        "the file ",
        "this book ",
        "this pdf ",
        "this document ",
        "this file ",
        "the whole ",
        "all of ",
    ] {
        if rest.to_ascii_lowercase().starts_with(article) {
            rest = rest[article.len()..].trim();
            any_file = true;
        }
    }
    let mut rest = rest.to_string();
    for keep in KEEP_IT {
        if rest.to_ascii_lowercase().ends_with(keep) {
            rest.truncate(rest.len() - keep.len());
            any_file = true;
        }
    }
    let path = rest
        .trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .trim()
        .to_string();
    let looks_like_file = path.contains(['.', '/', '~']) && !path.contains("://");
    let document = DOCUMENT_EXTENSIONS.contains(&extension(Path::new(&path)).as_str());
    (!path.is_empty() && looks_like_file && (any_file || document)).then_some(path)
}

/// `read <file>`, `learn from <file>`, `study <file>`.
pub struct ReadTool;

impl Tool for ReadTool {
    fn name(&self) -> &str {
        "read"
    }
    fn help(&self) -> &str {
        "read <file.pdf|docx|odt|epub|html>, learn from <file>: read a document, keep what it says and learn its commands (library)"
    }
    fn claims(&self, step: &str) -> bool {
        read_target(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        match read_target(step) {
            Some(path) => Decision::ReadDocument(path),
            None => Decision::Say("Usage: read <file>, e.g. read ~/Documents/guide.pdf".into()),
        }
    }
}

/// A question to the library: what to look for, and in which document (`None`: all).
#[derive(Debug, PartialEq)]
struct Question {
    query: String,
    only: Option<usize>,
    /// The library was named ("what does the book say …"): answer even a weak match, or say
    /// nothing was found. Otherwise ("how do I …") only a clear match is answered here.
    named: bool,
}

/// Words that name the library in a question ("the book", "my documents").
const LIBRARY_NAMES: &[&str] = &[
    "book",
    "books",
    "pdf",
    "pdfs",
    "document",
    "documents",
    "doc",
    "docs",
    "guide",
    "guides",
    "library",
    "file i read",
    "files i read",
];

/// Questions that ask how to do something, answered from the library when it clearly knows.
const HOW_QUESTIONS: &[&str] = &[
    "how do i ",
    "how can i ",
    "how to ",
    "how do you ",
    "how would i ",
    "how should i ",
    "which command ",
    "what command ",
    "what is the command ",
    "what's the command ",
];

impl Library {
    /// Which document `reference` names ("the book", "my documents", "the linux commands pdf"):
    /// `Some(None)` for all of them, `Some(Some(i))` for one, `None` if it names none.
    fn named(&self, reference: &str) -> Option<Option<usize>> {
        let r = reference
            .trim()
            .trim_start_matches("the ")
            .trim_start_matches("my ")
            .trim_start_matches("your ")
            .trim_start_matches("this ")
            .trim();
        if LIBRARY_NAMES.contains(&r) {
            return Some(None);
        }
        // "the linux commands book": the words before the library word name the document.
        let words: Vec<&str> = r
            .split_whitespace()
            .filter(|w| !LIBRARY_NAMES.contains(w))
            .collect();
        let matches = self.matching(&words.join(" "));
        match matches.as_slice() {
            [i] => Some(Some(*i)),
            _ if r.split_whitespace().any(|w| LIBRARY_NAMES.contains(&w)) => Some(None),
            _ => None,
        }
    }

    fn question(&self, step: &str) -> Option<Question> {
        if self.docs.is_empty() {
            return None;
        }
        let t = step.trim().trim_end_matches(['?', '!', '.']).to_lowercase();
        let ask = |reference: &str, query: &str| {
            let only = self.named(reference)?;
            let query = query.trim().trim_start_matches("about ").trim();
            (!query.is_empty()).then(|| Question {
                query: query.to_string(),
                only,
                named: true,
            })
        };
        // "what does the book say about tar", "what do my documents say about ssh keys"
        for opener in ["what does ", "what do ", "what did "] {
            if let Some(rest) = t.strip_prefix(opener)
                && let Some((reference, query)) = rest.split_once(" say ")
                && let Some(q) = ask(reference, query)
            {
                return Some(q);
            }
        }
        // "according to the book, how do I list hidden files"
        if let Some(rest) = t.strip_prefix("according to ") {
            let (reference, query) = rest
                .split_once(',')
                .or_else(|| rest.split_once(" how "))
                .or_else(|| rest.split_once(" what "))?;
            return ask(reference, query);
        }
        // "ask the book about tar", "search my documents for rsync", "look up tar in the book"
        if let Some(rest) = t.strip_prefix("ask ") {
            let (reference, query) = rest
                .split_once(" about ")
                .or_else(|| rest.split_once(' '))?;
            return ask(reference, query);
        }
        if let Some(rest) = t.strip_prefix("search ")
            && let Some((reference, query)) = rest.split_once(" for ")
        {
            return ask(reference, query);
        }
        for opener in ["look up ", "find "] {
            if let Some(rest) = t.strip_prefix(opener)
                && let Some((query, reference)) = rest.rsplit_once(" in ")
                && let Some(q) = ask(reference, query)
            {
                return Some(q);
            }
        }
        // "how do I show hidden files": from the library only when it clearly knows.
        let how = HOW_QUESTIONS.iter().any(|q| t.starts_with(q));
        if how {
            let hits = self.search(&t, None);
            let best = hits.first()?;
            let clear = best.matched >= 2 || (best.in_title >= 1 && terms(&t).len() == 1);
            return clear.then_some(Question {
                query: t,
                only: None,
                named: false,
            });
        }
        None
    }

    /// The answer to a question: the section that fits best, quoted, and the others that fit.
    fn answer(&self, q: &Question) -> String {
        let hits = self.search(&q.query, q.only);
        let Some(best) = hits.first() else {
            let which = match q.only {
                Some(i) => format!("\"{}\"", self.docs[i].name),
                None => "the documents I have read".to_string(),
            };
            return format!(
                "I found nothing about \"{}\" in {which}. `library` lists them.",
                q.query
            );
        };
        let doc = &self.docs[best.doc];
        let section = &doc.sections[best.section];
        let lines: Vec<&str> = section.text.lines().collect();
        let mut text = lines
            .iter()
            .take(SHOWN_LINES)
            .copied()
            .collect::<Vec<_>>()
            .join("\n");
        if lines.len() > SHOWN_LINES {
            text.push_str(&format!(
                "\n… ({} more lines in this section)",
                lines.len() - SHOWN_LINES
            ));
        }
        let mut answer = format!("From \"{}\", {}:\n{text}", doc.name, section.title);
        let more: Vec<String> = hits[1..]
            .iter()
            .filter(|h| h.score * 2.0 >= best.score)
            .take(3)
            .map(|h| self.docs[h.doc].sections[h.section].title.clone())
            .collect();
        if !more.is_empty() {
            answer.push_str(&format!("\n(Also about this: {}.)", more.join("; ")));
        }
        answer
    }

    fn list(&self) -> String {
        if self.docs.is_empty() {
            return "I haven't read any documents yet. Say `read <file>` (a PDF, Word, OpenDocument, EPUB, HTML or text file), e.g. read ~/Documents/guide.pdf.".to_string();
        }
        let mut lines = vec![format!(
            "I have read {}:",
            match self.docs.len() {
                1 => "1 document".to_string(),
                n => format!("{n} documents"),
            }
        )];
        for doc in &self.docs {
            lines.push(format!(
                "  {} ({} sections, read {}) from {}",
                doc.name,
                doc.sections.len(),
                doc.read,
                doc.source
            ));
        }
        lines.push(
            "Ask \"what does the book say about <topic>\", or \"how do I …\"; `library forget <name>` removes one."
                .to_string(),
        );
        lines.join("\n")
    }
}

/// `library`, `library forget <name>`, and questions to what was read.
pub struct LibraryTool {
    pub library: SharedLibrary,
}

impl Tool for LibraryTool {
    fn name(&self) -> &str {
        "library"
    }
    fn help(&self) -> &str {
        "library: the documents I have read; ask \"what does the book say about <topic>\" (library forget <name>)"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(
            step,
            &[
                "library",
                "my library",
                "documents",
                "my documents",
                "books",
            ],
        ) || after_prefix(step.trim(), "library forget").is_some()
            || self.library.borrow().question(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        if let Some(name) = after_prefix(step.trim(), "library forget") {
            let name = name.trim();
            if name.is_empty() {
                return Decision::Say("Usage: library forget <name>".to_string());
            }
            return Decision::Say(match self.library.borrow_mut().forget(name) {
                Ok(name) => format!("Forgot \"{name}\"."),
                Err(e) => format!("{e}."),
            });
        }
        let library = self.library.borrow();
        match library.question(step) {
            Some(q) => Decision::Say(library.answer(&q)),
            None => Decision::Say(library.list()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A guide in the shape of the owner's PDF (written for this test): pages with a header,
    /// a footer and a page number, a table of contents, and one section per command.
    fn guide() -> String {
        let page = |n: usize, body: &str| {
            format!(
                "Linux guide, printed 12/20/26\n{body}\nhttps://example.com/linux-guide\n{n}/4\n"
            )
        };
        [
            page(1, "Contents\n1. ls command\n2. du command\n3. tar command\n\nSkip to content"),
            page(
                2,
                "1. ls command\nThe ls command lists files and folders.\nSyntax:\nls [options] [directory_or_path]\n\nCommon options:\n• -a → shows hidden files, including those starting with a dot\n• -l → displays a detailed list with permissions\nExample:\nls -la /path/to/dir\n\nLists all files in /path/to/dir with details.\nSkip to content",
            ),
            page(
                3,
                "2. du command\nThe du command shows how much space files use.\nSyntax:\ndu [options] [path]\n\nCommon options:\n•\n-s → displays only a total for each argument\n• -h → shows sizes in human-readable units\nExample:\ndu -sh /var/log\n\nShows the total size of /var/log in readable units.\nSkip to content",
            ),
            page(
                4,
                "3. tar command\nThe tar command creates and extracts archives.\nSyntax:\ntar [options] archive files\n\nCommon options:\n• -c → creates a new archive\n• -x → extracts files from an archive\nExample:\ntar -czf archive.tar.gz notes.txt\n\nCreates a compressed archive of notes.txt.\nSkip to content",
            ),
        ]
        .join("\x0c")
    }

    #[test]
    fn test_clean_drops_what_every_page_repeats() {
        let text = clean(&guide());
        assert!(!text.contains("printed 12/20/26"), "{text}");
        assert!(!text.contains("example.com/linux-guide"));
        assert!(!text.contains("Skip to content"));
        assert!(!text.contains("3/4"));
        // Labels are kept even though most pages have them.
        assert!(text.contains("Syntax:"));
        assert!(text.contains("Example:"));
        assert!(!text.contains("\n\n\n"));
    }

    #[test]
    fn test_headings() {
        assert_eq!(
            heading("12. tar command").as_deref(),
            Some("12. tar command")
        );
        assert_eq!(heading("## Networking").as_deref(), Some("Networking"));
        assert_eq!(
            heading("3.2 Pipes and filters").as_deref(),
            Some("3.2 Pipes and filters")
        );
        assert_eq!(heading("NETWORK BASICS").as_deref(), Some("NETWORK BASICS"));
        assert_eq!(
            heading("Chapter 4: Users").as_deref(),
            Some("Chapter 4: Users")
        );
        // A numbered sentence, a long list item and plain text are not headings.
        assert_eq!(heading("1. Open a terminal."), None);
        assert_eq!(
            heading(
                "2. File and directory management commands that create, modify and organize files"
            ),
            None
        );
        assert_eq!(heading("The ls command lists files."), None);
        assert_eq!(heading("ls -la"), None);
        assert_eq!(heading("NAS"), None);
    }

    #[test]
    fn test_sections_skip_the_contents_and_join_parts() {
        let s = sections(&clean(&guide()), "Introduction");
        let titles: Vec<&str> = s.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Introduction",
                "1. ls command",
                "2. du command",
                "3. tar command"
            ]
        );
        assert!(s[2].text.starts_with("The du command shows"));
        // A heading that comes again later is a line of a table of contents the first time.
        let later = sections("# A\none\n# B\ntwo\n# A\nthree", "x");
        let titles: Vec<&str> = later.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(titles, ["x", "B", "A"]);
        assert_eq!(later[0].text, "# A\none");
        assert_eq!(later[2].text, "three");
        // The table of contents is text of the introduction.
        assert!(s[0].text.contains("1. ls command"));
        // A long section is split at a blank line.
        let long = format!("# Long\n{}", "line\n\n".repeat(80));
        let parts = sections(&long, "x");
        assert_eq!(parts[0].title, "Long");
        assert_eq!(parts[1].title, "Long (part 2)");
    }

    #[test]
    fn test_markup_to_text() {
        let html = "<html><head><title>T</title><style>p{}</style></head><body><h2>Pipes</h2><p>Use &amp; join &lt;b&gt;<br>next</p><script>x()</script></body></html>";
        let text = markup_to_text(html);
        assert!(text.contains("# Pipes"), "{text}");
        assert!(text.contains("Use & join <b>\nnext"));
        assert!(!text.contains("x()") && !text.contains("p{}"));
        let word = r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Intro</w:t></w:r></w:p><w:p><w:r><w:t>Hello</w:t></w:r></w:p>"#;
        let text = markup_to_text(word);
        assert_eq!(sections(&text, "x")[0].title, "Intro");
        assert_eq!(sections(&text, "x")[0].text, "Hello");
    }

    #[test]
    fn test_reader_commands() {
        let space = ARG_SPACE.to_string();
        assert_eq!(
            reader_command(Path::new("/d/a b.pdf")),
            format!("pdftotext -enc UTF-8 /d/a{space}b.pdf -")
        );
        assert_eq!(
            reader_command(Path::new("/d/a.docx")),
            "unzip -p /d/a.docx word/document.xml"
        );
        assert_eq!(
            reader_command(Path::new("/d/a.epub")),
            "unzip -p /d/a.epub *htm*"
        );
        assert_eq!(reader_command(Path::new("/d/a.md")), "readtext /d/a.md");
        // Each passes the safety check, even with shell characters in the file name.
        for file in [
            "/d/syntax & examples.pdf",
            "/d/a.docx",
            "/d/a.odt",
            "/d/b;c.md",
        ] {
            let command = reader_command(Path::new(file));
            assert!(
                crate::safety::check_with(&command, &BTreeMap::new(), None, &[]).is_ok(),
                "{command}"
            );
        }
        assert!(unreadable(Path::new("x.doc")).is_some());
        assert!(unreadable(Path::new("x.pdf")).is_none());
    }

    #[test]
    fn test_read_targets() {
        assert_eq!(read_target("read guide.pdf").as_deref(), Some("guide.pdf"));
        assert_eq!(
            read_target(
                "read /home/u/Documents/60 essential Linux commands with syntax & examples.pdf"
            )
            .as_deref(),
            Some("/home/u/Documents/60 essential Linux commands with syntax & examples.pdf")
        );
        assert_eq!(
            read_target("read \"~/My Books/a.epub\" and learn it").as_deref(),
            Some("~/My Books/a.epub")
        );
        assert_eq!(
            read_target("learn from notes/linux.md").as_deref(),
            Some("notes/linux.md")
        );
        assert_eq!(read_target("study ~/x.txt").as_deref(), Some("~/x.txt"));
        assert_eq!(read_target("read the book a.txt").as_deref(), Some("a.txt"));
        // A text file after the plain verb is shown, not read into the library.
        assert_eq!(read_target("read notes.txt"), None);
        assert_eq!(read_target("read the news"), None);
        assert_eq!(read_target("read https://example.com/a.pdf"), None);
    }

    fn library() -> Library {
        let text = clean(&guide());
        let mut lib = Library::load(None, false);
        lib.add(Document {
            name: "Linux guide".into(),
            source: "/d/linux-guide.pdf".into(),
            read: "2026-12-20".into(),
            sections: sections(&text, "Linux guide"),
        })
        .unwrap();
        lib
    }

    #[test]
    fn test_questions_are_answered_from_the_document() {
        let lib = library();
        let q = lib.question("what does the book say about tar?").unwrap();
        assert!(q.named);
        let answer = lib.answer(&q);
        assert!(
            answer.starts_with("From \"Linux guide\", 3. tar command:"),
            "{answer}"
        );
        assert!(answer.contains("tar -czf archive.tar.gz notes.txt"));
        // A short section with one of the words does not win over one with more of them.
        let mut page = Library::load(None, false);
        page.add(Document {
            name: "page".into(),
            source: "/d/page.html".into(),
            read: "2026-12-20".into(),
            sections: sections(
                &markup_to_text("<title>Vim tips</title><h2>Saving</h2><p>Type :w to save the file and :q to quit.</p><h2>Searching</h2><p>Type / and a word to search in the file.</p>"),
                "page",
            ),
        })
        .unwrap();
        let q = page.question("how do I save a file in vim").unwrap();
        assert!(page.answer(&q).starts_with("From \"page\", Saving:"));
        // "how do I …" only when it clearly fits.
        let q = lib.question("how do I show hidden files").unwrap();
        assert!(lib.answer(&q).contains("1. ls command"));
        assert_eq!(lib.question("how do I bake bread"), None);
        // By the document's name.
        assert!(lib.question("ask the linux guide about du").is_some());
        // Nothing found, but the book was named: say so.
        let q = lib
            .question("what does the book say about kubernetes")
            .unwrap();
        assert!(
            lib.answer(&q)
                .starts_with("I found nothing about \"kubernetes\"")
        );
        // Without documents, no question is the library's.
        assert_eq!(
            Library::load(None, false).question("what does the book say about tar"),
            None
        );
    }

    #[test]
    fn test_save_and_load() {
        let dir = std::env::temp_dir().join(format!("cyore-library-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut lib = Library::load(Some(dir.clone()), true);
        let mut doc = library().docs()[0].clone();
        doc.sections[1].text.push_str("\n## not a heading");
        lib.add(doc.clone()).unwrap();
        let loaded = Library::load(Some(dir.clone()), true);
        assert_eq!(loaded.docs().len(), 1);
        let back = &loaded.docs()[0];
        assert_eq!(back.name, doc.name);
        assert_eq!(back.sections.len(), doc.sections.len());
        assert!(back.sections[1].text.ends_with(" ## not a heading"));
        assert_eq!(lib.forget("guide").unwrap(), "Linux guide");
        assert!(Library::load(Some(dir.clone()), true).docs().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_commands_from_sections() {
        let s = sections(&clean(&guide()), "Linux guide");
        let ls = described(&s[1]).unwrap();
        assert_eq!(ls.program, "ls");
        assert!(
            ls.help.starts_with("Usage: ls [options] [directory]"),
            "{}",
            ls.help
        );
        assert!(ls.help.contains("  -a  shows hidden files"));
        assert_eq!(
            ls.examples,
            [(
                "ls -la /path/to/dir".to_string(),
                "Lists all files in /path/to/dir with details.".to_string()
            )]
        );
        // du: an option after a lone bullet; the example uses -s and -h together.
        let du = described(&s[2]).unwrap();
        let learned = forms_of(&du);
        let args: Vec<&str> = learned.forms.iter().map(|f| f.args.as_str()).collect();
        assert!(args.contains(&"-sh {file}"), "{args:?}");
        // tar: creating and extracting are never offered, nor an example that creates.
        let tar = described(&s[3]).unwrap();
        let learned = forms_of(&tar);
        assert!(
            learned
                .forms
                .iter()
                .all(|f| !f.args.contains("-c") && !f.args.contains("-x")),
            "{:?}",
            learned.forms
        );
        // The introduction is about no program.
        assert_eq!(described(&s[0]), None);
    }

    #[test]
    fn test_usage_names() {
        assert_eq!(
            usage_names("locate [options] keyword"),
            "locate [options] pattern"
        );
        assert_eq!(
            usage_names("ls [options] [directory_or_path]"),
            "ls [options] [directory]"
        );
        assert_eq!(
            usage_names("ping [options] [hostname_or_ip]"),
            "ping [options] [hostname]"
        );
        assert_eq!(
            usage_names("tar [options] tar_file_name file1"),
            "tar [options] file file1"
        );
        assert_eq!(
            usage_names("rsync [options] source destination"),
            "rsync [options] source destination"
        );
    }

    #[test]
    fn test_generalise() {
        assert_eq!(
            generalise(&["-sh", "/var/log"]).as_deref(),
            Some("-sh {file}")
        );
        assert_eq!(
            generalise(&["-c", "4", "example.com"]).as_deref(),
            Some("-c {count} {host}")
        );
        assert_eq!(
            generalise(&["a.txt", "b.txt"]).as_deref(),
            Some("{file} {file2}")
        );
        assert_eq!(
            generalise(&["status", "nginx"]).as_deref(),
            Some("status nginx")
        );
        assert_eq!(generalise(&["-avz", "dir/", "user@host:/x"]), None);
        assert_eq!(generalise(&["*.log"]), None);
    }
}
