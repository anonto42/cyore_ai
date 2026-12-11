# Testing

In a learning project, a wrong gradient can still produce a network that seems to learn, only worse. The tests exist to prove the math, not just to check that the code runs.

## The local gate
`make check` runs everything CI runs, in this order:

| Step | Command | Fails when |
|---|---|---|
| Format | `cargo fmt --all -- --check` | Any file is not `rustfmt`-clean |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | Clippy reports any warning |
| Tests | `cargo test --workspace` | Any unit test fails |
| Build | `cargo build --release -p $(CRATE)` | The optimised binary does not build |

`make spec` validates the OpenSpec specs and active changes with `--strict`. CI (`.github/workflows/ci.yml`) runs both inside the Nix dev shell on every push and pull request.

Tests never need downloaded data: the MNIST tests use small synthetic examples, so a fresh clone is green.

---

## What every numerical component must have

### 1. Numerical gradient check
Each backward pass is compared against central finite differences:

```
numeric  = (L(w + ε) − L(w − ε)) / 2ε          ε = 1e-5
analytic = what backprop computed
rel_err  = |analytic − numeric| / max(|analytic| + |numeric|, 1e-8)   must be < 1e-4
```

`mnist`'s `test_gradients_match_finite_differences` nudges the weights and biases of a small network one at a time and compares each with what `backward` computed. The tiny GPT (`intent/tests/gpt_gradient_check.rs`) does the same for Burn's autodiff, in f64.

### 2. Known values
Small hand-computed cases: `sigmoid(0) = 0.5`, `sigmoid'(0.5) = 0.25`, a softmax of equal scores is uniform, and the cross-entropy of a perfect prediction is 0.

### 3. Ordering bugs
`mnist` keeps gradients and updates apart: `backward` only *adds* into `Gradients`, and `apply` steps and zeroes them (`test_apply_updates_and_zeroes`), so a gradient can never be computed from already-updated weights.

### 4. Reproducibility
- The same seed gives the same `Rng` sequence and identical initial weights.
- Seed 0 is remapped, so the generator never gets stuck emitting zeros.
- `mnist` also tests that the same seed gives the same per-epoch shuffle. Two full runs with the same seed were checked by hand to print byte-identical loss and accuracy.

### 5. Convergence
`mnist`'s `test_overfits_tiny_set` requires a small network to learn a handful of examples by heart; the intent models and the GPT have the same kind of test.

### 6. Input validation (`mnist`)
The IDX loader rejects a wrong magic number, a truncated header or body, trailing bytes, a non-28×28 shape, mismatched image and label counts, and labels above 9, each with a clear error message. The CLI parser rejects unknown flags, missing values and non-positive numbers.

---

## Conventions
- Unit tests live next to the code in `#[cfg(test)] mod tests`.
- Compare floats with a tolerance (`(a - b).abs() < 1e-6`), never `==`, except for exact zeros.
- Training tests always use a fixed seed.
- `unwrap()` is fine in tests and nowhere else on user-input paths.
