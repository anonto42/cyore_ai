// Scope gate (add-scope-gate): only investigate targets the operator declared.
//
// ARTEX will not explore assets outside a declared scope. Cyore's recon tools already refuse the
// public internet for scans, but nothing otherwise stops a `whois` or `shodan` on a target that is
// not part of the engagement. The scope gate lets the operator list the targets this session may
// probe; the active-recon tools then refuse anything outside it. It is opt-in: an empty scope gates
// nothing, so Cyore behaves exactly as before until a scope is declared.
//
// A declared target is one of: a host name (`localhost`), a domain (`example.com`, which also
// covers its subdomains), an IPv4 address (`192.168.1.10`), or an IPv4 CIDR range
// (`192.168.1.0/24`). A command's target is matched against the scope with those rules.
//
// Like rules.rs: one store shared with its tool, atomic writes, nothing saved in a dry run (but the
// scope still holds for the session), and a bound on how many targets are kept.

use std::cell::RefCell;
use std::fs;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::rc::Rc;

use crate::memory::Memory;
use crate::tools::{Decision, Tool, after_prefix};

/// Keep at most this many scope entries.
pub const MAX_SCOPE: usize = 200;

pub type SharedScope = Rc<RefCell<ScopeStore>>;

pub struct ScopeStore {
    /// Declared targets, lowercased, in the order added.
    targets: Vec<String>,
    file: Option<PathBuf>,
    save: bool,
}

impl ScopeStore {
    pub fn load(file: Option<PathBuf>, save: bool) -> Self {
        let mut targets = Vec::new();
        if let Some(file) = &file
            && let Ok(text) = fs::read_to_string(file)
        {
            for line in text.lines() {
                let t = line.trim().to_ascii_lowercase();
                if !t.is_empty() && !t.starts_with('#') {
                    targets.push(t);
                }
            }
        }
        ScopeStore {
            targets,
            file,
            save,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.targets.is_empty()
    }

    pub fn len(&self) -> usize {
        self.targets.len()
    }

    pub fn targets(&self) -> impl Iterator<Item = &String> {
        self.targets.iter()
    }

    pub fn saves(&self) -> bool {
        self.save && self.file.is_some()
    }

    /// Add a target (lowercased). Returns an error message if it is empty or the store is full, or
    /// the 1-based index (new, or the existing one if already present).
    pub fn add(&mut self, target: &str) -> Result<(usize, bool), String> {
        let target = target.trim().to_ascii_lowercase();
        if target.is_empty() {
            return Err("a scope needs a target: a host, domain, IP or CIDR range.".to_string());
        }
        if target.split_whitespace().count() != 1 {
            return Err("one target at a time: scope add example.com".to_string());
        }
        if let Some(i) = self.targets.iter().position(|t| t == &target) {
            return Ok((i + 1, false));
        }
        if self.targets.len() >= MAX_SCOPE {
            return Err(format!("the scope already has {MAX_SCOPE} targets."));
        }
        self.targets.push(target);
        self.persist();
        Ok((self.targets.len(), true))
    }

    /// Remove target `n` (1-based). Returns it if it existed.
    pub fn remove(&mut self, n: usize) -> Option<String> {
        if n == 0 || n > self.targets.len() {
            return None;
        }
        let target = self.targets.remove(n - 1);
        self.persist();
        Some(target)
    }

    /// Empty the scope. Returns how many were removed.
    pub fn clear(&mut self) -> usize {
        let n = self.targets.len();
        self.targets.clear();
        self.persist();
        n
    }

    /// Is `target` inside the declared scope? With an empty scope this is always true (no gate).
    pub fn allows(&self, target: &str) -> bool {
        self.targets.is_empty()
            || self
                .targets
                .iter()
                .any(|entry| matches_target(entry, &target.trim().to_ascii_lowercase()))
    }

    fn persist(&self) {
        if !self.saves() {
            return;
        }
        let Some(file) = &self.file else { return };
        let body: String = self.targets.iter().map(|t| format!("{t}\n")).collect();
        if let Some(dir) = file.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let tmp = file.with_extension("txt.tmp");
        if fs::write(&tmp, &body).is_ok() {
            let _ = fs::rename(&tmp, file);
        }
    }
}

/// Does a scope `entry` cover `target` (both lowercased)?
fn matches_target(entry: &str, target: &str) -> bool {
    if entry == target {
        return true;
    }
    // A CIDR entry covers an IPv4 address inside it.
    if let Some((base, bits)) = parse_cidr(entry)
        && let Ok(ip) = target.parse::<Ipv4Addr>()
    {
        return in_cidr(ip, base, bits);
    }
    // A domain entry covers its subdomains (example.com covers api.example.com), but only when the
    // entry is a name, not an IP or CIDR.
    if !entry.contains('/') && entry.parse::<Ipv4Addr>().is_err() && entry.contains('.') {
        return target.ends_with(&format!(".{entry}"));
    }
    false
}

/// Parse `base/bits` as an IPv4 CIDR. `None` if it is not one.
fn parse_cidr(text: &str) -> Option<(Ipv4Addr, u8)> {
    let (base, bits) = text.split_once('/')?;
    let base: Ipv4Addr = base.parse().ok()?;
    let bits: u8 = bits.parse().ok()?;
    (bits <= 32).then_some((base, bits))
}

/// Is `ip` inside the CIDR `base/bits`?
fn in_cidr(ip: Ipv4Addr, base: Ipv4Addr, bits: u8) -> bool {
    // A /0 covers everything; shifting a u32 by 32 is undefined, so handle it on its own.
    if bits == 0 {
        return true;
    }
    let mask: u32 = u32::MAX << (32 - bits);
    (u32::from(ip) & mask) == (u32::from(base) & mask)
}

/// The target a command investigates, for the scope gate, or `None` for a command the gate does
/// not cover. Only the active-recon tools are gated: scans (`portscan`/`netscan`), `whois`, and
/// `shodan` (whose IP is in the InternetDB URL). Reading a page or searching is not a target probe.
pub fn command_target(program: &str, args: &[String]) -> Option<String> {
    match program {
        "portscan" | "netscan" | "whois" => args.first().cloned(),
        "lightpanda" => args
            .last()
            .and_then(|url| url.strip_prefix(crate::webtext::INTERNETDB))
            .map(str::to_string),
        _ => None,
    }
}

// ------------------------------------------------------------------------------------------------
// Tool: `scope add/remove/clear`, and `scope` to list.

const SCOPE_USAGE: &str = "scope add <target> (a host, domain, IP or CIDR) — only these may be \
    scanned, whois'd or looked up on Shodan; scope lists them, scope remove <n>, scope clear.";

pub struct ScopeTool {
    pub scope: SharedScope,
}

impl Tool for ScopeTool {
    fn name(&self) -> &str {
        "scope"
    }
    fn help(&self) -> &str {
        "scope add <host/domain/IP/CIDR>: confine scan/whois/shodan to these targets; scope lists them; scope remove <n>; scope clear"
    }
    fn claims(&self, step: &str) -> bool {
        crate::tools::is_word(step, &["scope"]) || after_prefix(step.trim(), "scope").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let body = after_prefix(step.trim(), "scope")
            .unwrap_or_default()
            .trim();
        // `scope` alone: list.
        if body.is_empty() {
            let store = self.scope.borrow();
            if store.is_empty() {
                return Decision::Say(
                    "No scope declared, so scan/whois/shodan are not confined. Add one with: scope add example.com."
                        .to_string(),
                );
            }
            let mut lines = vec![format!("Scope ({} target(s)):", store.len())];
            lines.extend(
                store
                    .targets()
                    .enumerate()
                    .map(|(i, t)| format!("  {}. {t}", i + 1)),
            );
            lines.push(
                "Only these may be scanned, whois'd or looked up. scope clear removes all."
                    .to_string(),
            );
            return Decision::Say(lines.join("\n"));
        }
        // `scope clear`.
        if body.eq_ignore_ascii_case("clear") {
            let n = self.scope.borrow_mut().clear();
            return Decision::Say(match n {
                0 => "The scope was already empty.".to_string(),
                _ => format!("Scope cleared ({n} target(s) removed). Recon is no longer confined."),
            });
        }
        // `scope remove <n>` / `scope forget <n>`.
        for word in ["remove", "forget", "delete"] {
            if let Some(rest) = body
                .strip_prefix(word)
                .filter(|r| r.is_empty() || r.starts_with(char::is_whitespace))
            {
                return match rest.trim().parse::<usize>() {
                    Ok(n) => match self.scope.borrow_mut().remove(n) {
                        Some(t) => Decision::Say(format!("Removed from scope: {t}.")),
                        None => Decision::Say(format!("There is no scope target {n}.")),
                    },
                    Err(_) => Decision::Say("Which target? Try \"scope remove 1\".".to_string()),
                };
            }
        }
        // `scope add <target>`.
        if let Some(rest) = body
            .strip_prefix("add")
            .filter(|r| r.is_empty() || r.starts_with(char::is_whitespace))
        {
            let target = rest.trim();
            let mut store = self.scope.borrow_mut();
            let saves = store.saves();
            return match store.add(target) {
                Ok((n, true)) if saves => Decision::Say(format!(
                    "Added to scope ({n}): {target}. Recon is now confined to the scope."
                )),
                Ok((n, true)) => Decision::Say(format!(
                    "Added to scope ({n}) for this session (dry run — not saved): {target}."
                )),
                Ok((_, false)) => Decision::Say(format!("{target} is already in the scope.")),
                Err(e) => Decision::Say(format!("Could not add that target: {e}")),
            };
        }
        Decision::Say(SCOPE_USAGE.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> SharedScope {
        Rc::new(RefCell::new(ScopeStore::load(None, true)))
    }

    #[test]
    fn empty_scope_allows_everything() {
        let s = ScopeStore::load(None, true);
        assert!(s.allows("anything.com"));
        assert!(s.allows("8.8.8.8"));
    }

    #[test]
    fn domain_covers_subdomains_only() {
        let mut s = ScopeStore::load(None, true);
        s.add("example.com").unwrap();
        assert!(s.allows("example.com"));
        assert!(s.allows("api.example.com"));
        assert!(s.allows("a.b.example.com"));
        assert!(!s.allows("example.org"));
        assert!(!s.allows("notexample.com"));
        assert!(!s.allows("evil.com"));
    }

    #[test]
    fn ipv4_and_cidr() {
        let mut s = ScopeStore::load(None, true);
        s.add("192.168.1.0/24").unwrap();
        s.add("10.0.0.5").unwrap();
        assert!(s.allows("192.168.1.10"));
        assert!(s.allows("192.168.1.255"));
        assert!(!s.allows("192.168.2.1"));
        assert!(s.allows("10.0.0.5"));
        assert!(!s.allows("10.0.0.6"));
    }

    #[test]
    fn command_target_only_for_recon() {
        let a = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            command_target("whois", &a(&["example.com"])),
            Some("example.com".into())
        );
        assert_eq!(
            command_target("portscan", &a(&["192.168.1.1", "80"])),
            Some("192.168.1.1".into())
        );
        assert_eq!(
            command_target("netscan", &a(&["192.168.1.0/24"])),
            Some("192.168.1.0/24".into())
        );
        // Shodan's IP is in the InternetDB URL.
        let url = format!("{}1.2.3.4", crate::webtext::INTERNETDB);
        assert_eq!(
            command_target("lightpanda", &a(&["--flag", &url])),
            Some("1.2.3.4".into())
        );
        // A web page read or a search (lightpanda with any other URL) is not gated.
        assert_eq!(
            command_target("lightpanda", &a(&["https://example.com/page"])),
            None
        );
        assert_eq!(command_target("cat", &a(&["notes.txt"])), None);
    }

    #[test]
    fn tool_add_list_remove_clear() {
        let scope = store();
        let tool = ScopeTool {
            scope: scope.clone(),
        };
        let out = match tool.decide("scope add example.com", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(out.to_lowercase().contains("added to scope"), "{out}");
        let listed = match tool.decide("scope", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(listed.contains("1. example.com"), "{listed}");
        // Adding again is idempotent.
        let again = match tool.decide("scope add example.com", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(again.contains("already in the scope"), "{again}");
        // Remove, then clear.
        tool.decide("scope add other.com", &Memory::default());
        tool.decide("scope remove 1", &Memory::default());
        assert_eq!(scope.borrow().len(), 1);
        let cleared = match tool.decide("scope clear", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(cleared.contains("cleared"), "{cleared}");
        assert!(scope.borrow().is_empty());
    }

    #[test]
    fn slash_zero_cidr_covers_all() {
        assert!(in_cidr(
            "8.8.8.8".parse().unwrap(),
            "0.0.0.0".parse().unwrap(),
            0
        ));
    }
}
