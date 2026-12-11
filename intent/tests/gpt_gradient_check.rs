// Gradient check for the tiny GPT (add-tiny-gpt; the repo's rule: every backward pass is proven
// by finite differences). Autodiff gives ∂𝓛/∂w for every weight at once; here a few of them are
// recomputed the slow, obvious way:
//
//   ∂𝓛/∂w ≈ (𝓛(w + ε) − 𝓛(w − ε)) / 2ε        (central difference, error O(ε²))
//
// It runs in its own test binary because it needs f64: in f32, 𝓛 ≈ 5.7 is only stored to
// ~5e-7, which swamps the tiny differences small gradients make. A device's number type can be
// set once per process, before any tensor exists, so it cannot share a process with the other
// tests.

use burn::module::Param;
use burn::prelude::*;
use burn::tensor::FloatDType;
use intent::gpt::{Gpt, GptConfig};

#[test]
fn test_gradient_check() {
    let mut device = Device::flex();
    device
        .configure(FloatDType::F64)
        .expect("f64 on the CPU backend");
    let device = device.autodiff();
    device.seed(7);

    let model = Gpt::new(&GptConfig::tiny(300), &device);
    let ints =
        |v: &[i64]| Tensor::<2, Int>::from_data(TensorData::new(v.to_vec(), [2, 4]), &device);
    let inputs = ints(&[5, 17, 260, 42, 99, 3, 7, 150]);
    let targets = ints(&[17, 260, 42, 8, 3, 7, 150, 299]);
    // Two targets get weight 0, as user words do in training.
    let weights = Tensor::<2>::from_data(
        TensorData::new(vec![1.0f64, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0], [2, 4]),
        &device,
    );
    let loss_of = |m: &Gpt| -> f64 {
        m.loss(inputs.clone(), targets.clone(), weights.clone())
            .into_scalar::<f64>()
    };
    let grads = model
        .loss(inputs.clone(), targets.clone(), weights.clone())
        .backward();

    for k in 0..3 {
        let mut probe = model.clone();
        let (name, param) = probe.probe_weights().into_iter().nth(k).unwrap();
        let shape = param.val().dims();
        let analytic: Vec<f64> = param
            .grad(&grads)
            .expect("gradient exists")
            .into_data()
            .iter::<f64>()
            .collect();
        let values: Vec<f64> = param.val().into_data().iter::<f64>().collect();
        // The five largest gradients (a near-zero one would make the relative error meaningless).
        let mut order: Vec<usize> = (0..analytic.len()).collect();
        order.sort_by(|&a, &b| analytic[b].abs().total_cmp(&analytic[a].abs()));
        for &i in order.iter().take(5) {
            let eps = 1e-5;
            let at = |delta: f64| {
                let mut v = values.clone();
                v[i] += delta;
                let mut m = model.clone();
                let (_, p) = m.probe_weights().into_iter().nth(k).unwrap();
                *p = Param::from_tensor(Tensor::from_data(TensorData::new(v, shape), &device));
                loss_of(&m)
            };
            let numeric = (at(eps) - at(-eps)) / (2.0 * eps);
            let a = analytic[i];
            let rel = (a - numeric).abs() / a.abs().max(numeric.abs()).max(1e-12);
            assert!(
                rel < 1e-4,
                "{name}[{i}]: autodiff {a}, numeric {numeric}, rel {rel}"
            );
        }
    }
}
