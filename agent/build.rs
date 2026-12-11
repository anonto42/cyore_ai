// Stage 4: embed the int8 model in the `cyore` binary when one has been trained.
//
// `include_bytes!` refuses to compile if its file is missing, so this script always writes the
// two files into OUT_DIR: copies of `model-q8.bpk` and `meta.json` from the model directory if
// both exist, or empty placeholders otherwise. `src/embedded.rs` treats empty as "no embedded
// model", and `cyore` then loads from disk. A fresh clone therefore builds without a model.
//
// Model directories: $CYORE_MODEL_DIR (default <workspace>/data/models/intent) for the joint
// model, and $CYORE_SEQ2SEQ_DIR (default <workspace>/data/models/seq2seq) for the transformer
// (`cyore --brain transformer`, add-transformer-brain), and $CYORE_GPT_DIR (default
// <workspace>/data/models/gpt) for the tiny GPT (`cyore --brain gpt`, add-tiny-gpt), which also
// needs its tokenizer.json. Each is embedded only if trained.

use std::env;
use std::fs;
use std::path::PathBuf;

/// Copy `weights` and `meta` from `dir` into OUT_DIR under the given names, or write empty
/// placeholders when either is missing.
fn embed(dir: &std::path::Path, out: &std::path::Path, weights_name: &str, meta_name: &str) {
    let weights = dir.join("model-q8.bpk");
    let meta = dir.join("meta.json");
    println!("cargo:rerun-if-changed={}", weights.display());
    println!("cargo:rerun-if-changed={}", meta.display());
    let (weight_bytes, meta_bytes) = if weights.is_file() && meta.is_file() {
        (
            fs::read(&weights).expect("read model-q8.bpk"),
            fs::read(&meta).expect("read meta.json"),
        )
    } else {
        (Vec::new(), Vec::new())
    };
    fs::write(out.join(weights_name), weight_bytes).expect("write embedded weights");
    fs::write(out.join(meta_name), meta_bytes).expect("write embedded meta");
}

/// The GPT: weights, meta and tokenizer, all three or none.
fn embed_gpt(dir: &std::path::Path, out: &std::path::Path) {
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
    let dir = env::var("CYORE_MODEL_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest.join("../data/models/intent"));
    println!("cargo:rerun-if-env-changed=CYORE_MODEL_DIR");
    println!("cargo:rerun-if-env-changed=CYORE_SEQ2SEQ_DIR");
    println!("cargo:rerun-if-env-changed=CYORE_GPT_DIR");
    embed(&dir, &out, "model-q8.bpk", "meta.json");
    let seq2seq = env::var("CYORE_SEQ2SEQ_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest.join("../data/models/seq2seq"));
    embed(&seq2seq, &out, "seq2seq-q8.bpk", "seq2seq-meta.json");
    let gpt = env::var("CYORE_GPT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest.join("../data/models/gpt"));
    embed_gpt(&gpt, &out);
}
