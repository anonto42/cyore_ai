// Stage 4: embed the int8 GPT in the `cyore` binary when one has been trained (use-gpt-only).
//
// `include_bytes!` refuses to compile if its file is missing, so this script always writes the
// three files into OUT_DIR: copies of `model-q8.bpk`, `meta.json` and `tokenizer.json` from the
// model directory if all three exist, or empty placeholders otherwise. `src/embedded.rs` treats
// empty as "no embedded model", and `cyore` then loads from disk. A fresh clone therefore builds
// without a model.
//
// Model directory: $CYORE_GPT_DIR, default <workspace>/data/models/gpt (`make gpt-train`, then
// `make gpt-quantize`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// The GPT: weights, meta and tokenizer, all three or none.
fn embed_gpt(dir: &Path, out: &Path) {
    let files = ["model-q8.bpk", "meta.json", "tokenizer.json"];
    let names = ["gpt-q8.bpk", "gpt-meta.json", "gpt-tokenizer.json"];
    for f in files {
        println!("cargo:rerun-if-changed={}", dir.join(f).display());
    }
    let all = files.iter().all(|f| dir.join(f).is_file());
    for (f, name) in files.iter().zip(names) {
        let bytes = if all {
            fs::read(dir.join(f)).expect("read the GPT model files")
        } else {
            Vec::new()
        };
        fs::write(out.join(name), bytes).expect("write embedded GPT files");
    }
}

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let manifest =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    println!("cargo:rerun-if-env-changed=CYORE_GPT_DIR");
    let gpt = env::var("CYORE_GPT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest.join("../data/models/gpt"));
    embed_gpt(&gpt, &out);
}
