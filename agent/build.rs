// Stage 4: embed Cyore's int8 router in the `cyore` binary when it has been trained.
//
// `include_bytes!` refuses to compile if its file is missing, so this script always writes every
// file into OUT_DIR: copies of the model files if both exist, or empty
// placeholders otherwise. `src/embedded.rs` treats empty as "not embedded", and `cyore` then
// loads that brain from disk (or goes without it). A fresh clone therefore builds without models.
//
// Router: `model-q8.bpk` + `meta.json` from $CYORE_ROUTER_DIR, default
// <workspace>/data/models/router (`make router-train`, then `make router-quantize`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Copy a brain's `files` from `dir` into OUT_DIR under `names`: all of them, or empty
/// placeholders for all of them, so a half model is never embedded.
fn embed(dir: &Path, out: &Path, files: &[&str], names: &[&str]) {
    for f in files {
        println!("cargo:rerun-if-changed={}", dir.join(f).display());
    }
    let all = files.iter().all(|f| dir.join(f).is_file());
    for (f, name) in files.iter().zip(names) {
        let bytes = if all {
            fs::read(dir.join(f)).expect("read the model files")
        } else {
            Vec::new()
        };
        fs::write(out.join(name), bytes).expect("write embedded model files");
    }
}

/// The directory in $var, or `default` under the workspace.
fn model_dir(var: &str, manifest: &Path, default: &str) -> PathBuf {
    println!("cargo:rerun-if-env-changed={var}");
    env::var(var)
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest.join(default))
}

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let manifest =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let router = model_dir("CYORE_ROUTER_DIR", &manifest, "../data/models/router");
    embed(
        &router,
        &out,
        &["model-q8.bpk", "meta.json"],
        &["router-q8.bpk", "router-meta.json"],
    );
}
