# Tasks

- [x] 1. Record the development baseline (94.4% intent / 92.5% command) and the probe results with the current model
- [x] 2. Add `do: (search|scan) [the] {dir} [folder] for [the (word|text|string)] {text}` to `search_text` in `dataset/src/catalog.rs`
- [x] 3. `make commands-data` and `make intent-train` (seed 42); development accuracy must not drop, otherwise restore the old model and record the miss
- [x] 4. Re-run the probes from design.md
- [x] 5. `make intent-quantize` (int8 within 1 point of f32), rebuild `cyore`, and check `cyore --dry-run search src for TODO`
- [x] 6. One final test look; record development, test and probe results in `project-status.md`
- [x] 7. `make check` and `openspec validate fix-search-folder-phrasing --strict` pass
