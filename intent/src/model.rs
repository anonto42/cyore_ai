// The networks (math in design.md, "The Math").
//
// JointModel: embedding (+ character n-gram pieces) → bidirectional GRU → two heads.
//   intent head: mean of the GRU outputs over the sentence → linear → (softmax) one of N intents
//   slot head:   each word's GRU output → linear → (softmax) one of T tags
// BagOfWords: the baseline. Word counts → linear → ReLU → linear, intent only.
//
// The heads return raw scores (logits); softmax is applied by the loss during training and by
// `Predictor` at prediction time.

use burn::nn::{BiGru, BiGruConfig, Embedding, EmbeddingConfig, Linear, LinearConfig, Relu};
use burn::prelude::*;
use serde::{Deserialize, Serialize};

/// Sizes needed to rebuild the network before loading saved weights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelConfig {
    pub vocab_size: usize,
    pub n_intents: usize,
    pub n_tags: usize,
    pub d_embed: usize,
    pub d_hidden: usize,
    /// Rows of the character n-gram table (add-char-ngrams); 0 = no n-grams. Models saved
    /// before n-grams existed have no such field in meta.json and load with 0.
    #[serde(default)]
    pub ngram_buckets: usize,
}

#[derive(Module, Debug)]
pub struct JointModel {
    embed: Embedding,
    /// Character n-gram embeddings, `ngram_buckets + 1` rows (row 0 = "no piece"). Named
    /// `pieces`, not `ngram_embed`, so the quantizer's "embed" parameter group does not match it
    /// twice (store.rs).
    pieces: Option<Embedding>,
    encoder: BiGru,
    intent_head: Linear,
    slot_head: Linear,
}

impl JointModel {
    pub fn new(config: &ModelConfig, device: &Device) -> Self {
        // Each GRU direction has d_hidden units; the two are concatenated.
        let d_out = 2 * config.d_hidden;
        JointModel {
            embed: EmbeddingConfig::new(config.vocab_size, config.d_embed).init(device),
            pieces: (config.ngram_buckets > 0).then(|| {
                EmbeddingConfig::new(config.ngram_buckets + 1, config.d_embed).init(device)
            }),
            encoder: BiGruConfig::new(config.d_embed, config.d_hidden, true).init(device),
            intent_head: LinearConfig::new(d_out, config.n_intents).init(device),
            slot_head: LinearConfig::new(d_out, config.n_tags).init(device),
        }
    }

    /// ids: [batch, len], grams: [batch, len, MAX_NGRAMS] (0 = no piece; ignored without an
    /// n-gram table) → (intent logits [batch, n_intents], slot logits [batch, len, n_tags])
    pub fn forward(&self, ids: Tensor<2, Int>, grams: Tensor<3, Int>) -> (Tensor<2>, Tensor<3>) {
        let mut embedded = self.embed.forward(ids); // [b, n, d_embed]
        if let Some(pieces) = &self.pieces {
            embedded = embedded + mean_of_pieces(pieces, grams);
        }
        let (states, _) = self.encoder.forward(embedded, None); // [b, n, 2·d_hidden]
        // Mean pooling: one vector for the whole sentence. Batches have no padding
        // (equal-length buckets), so a plain mean is exact.
        let sentence = states.clone().mean_dim(1).squeeze_dim::<2>(1); // [b, 2·d_hidden]
        (
            self.intent_head.forward(sentence),
            self.slot_head.forward(states),
        )
    }
}

/// For each word, the mean of its n-gram embeddings (design.md, "The math"):
///   pooled[b, t] = (1 / |G|) · Σ_{g ∈ G} N[g],   G = the word's non-zero n-gram ids
/// and a zero vector for words without n-grams. The mask removes the padding (id 0) from the sum
/// and the count; the count is at least 1, so a word with no pieces gives 0/1 = 0, not 0/0.
pub fn mean_of_pieces(table: &Embedding, grams: Tensor<3, Int>) -> Tensor<3> {
    let [b, n, k] = grams.dims();
    let mask = grams.clone().greater_elem(0).float(); // [b, n, k]: 1 = a real piece
    let count = mask.clone().sum_dim(2).clamp_min(1.0); // [b, n, 1]
    let vectors = table.forward(grams.reshape([b, n * k])); // [b, n·k, d]
    let d = vectors.dims()[2];
    let vectors = vectors.reshape([b, n, k, d]);
    let masked = vectors * mask.unsqueeze_dim::<4>(3); // padding rows × 0
    masked.sum_dim(2).squeeze_dim::<3>(2) / count // [b, n, d]
}

#[derive(Module, Debug)]
pub struct BagOfWords {
    hidden: Linear,
    relu: Relu,
    output: Linear,
}

impl BagOfWords {
    pub fn new(vocab_size: usize, d_hidden: usize, n_intents: usize, device: &Device) -> Self {
        BagOfWords {
            hidden: LinearConfig::new(vocab_size, d_hidden).init(device),
            relu: Relu::new(),
            output: LinearConfig::new(d_hidden, n_intents).init(device),
        }
    }

    /// counts: [batch, vocab] → intent logits [batch, n_intents]
    pub fn forward(&self, counts: Tensor<2>) -> Tensor<2> {
        self.output
            .forward(self.relu.forward(self.hidden.forward(counts)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ngrams::MAX_NGRAMS;
    use burn::tensor::activation::softmax;

    #[test]
    fn test_joint_output_shapes() {
        let device = Device::flex();
        let config = ModelConfig {
            vocab_size: 20,
            n_intents: 51,
            n_tags: 8,
            d_embed: 8,
            d_hidden: 8,
            ngram_buckets: 16,
        };
        let model = JointModel::new(&config, &device);
        let ids = Tensor::<2, Int>::from_data(
            TensorData::new(vec![1i64, 2, 3, 4, 5, 6], [2, 3]),
            &device,
        );
        let grams = Tensor::<3, Int>::from_data(
            TensorData::new(vec![3i64; 2 * 3 * MAX_NGRAMS], [2, 3, MAX_NGRAMS]),
            &device,
        );
        let (intents, slots) = model.forward(ids, grams);
        assert_eq!(intents.dims(), [2, 51]);
        assert_eq!(slots.dims(), [2, 3, 8]);
        let probs: Vec<f32> = softmax(intents, 1).into_data().iter::<f32>().collect();
        for row in probs.chunks(51) {
            assert!((row.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn test_mean_of_pieces_by_hand() {
        let device = Device::flex();
        let table = EmbeddingConfig::new(5, 2).init(&device);
        let rows: Vec<f32> = table.weight.val().into_data().iter::<f32>().collect();
        let row = |i: usize| [rows[2 * i], rows[2 * i + 1]];
        // Word 0 has pieces 1, 3 (and two padding slots); word 1 has none.
        let grams = Tensor::<3, Int>::from_data(
            TensorData::new(vec![1i64, 3, 0, 0, 0, 0, 0, 0], [1, 2, 4]),
            &device,
        );
        let pooled: Vec<f32> = mean_of_pieces(&table, grams)
            .into_data()
            .iter::<f32>()
            .collect();
        let want = [(row(1)[0] + row(3)[0]) / 2.0, (row(1)[1] + row(3)[1]) / 2.0];
        assert!((pooled[0] - want[0]).abs() < 1e-6 && (pooled[1] - want[1]).abs() < 1e-6);
        // Padding is ignored: row 0 never leaks in, and a word without pieces gives zeros.
        assert_eq!(&pooled[2..], &[0.0, 0.0]);
    }

    #[test]
    fn test_no_table_when_off() {
        let device = Device::flex();
        let config = ModelConfig {
            vocab_size: 10,
            n_intents: 3,
            n_tags: 2,
            d_embed: 4,
            d_hidden: 4,
            ngram_buckets: 0,
        };
        let model = JointModel::new(&config, &device);
        assert!(model.pieces.is_none());
        // Old meta.json without the field: 0.
        let old: ModelConfig = serde_json::from_str(
            r#"{"vocab_size":10,"n_intents":3,"n_tags":2,"d_embed":4,"d_hidden":4}"#,
        )
        .unwrap();
        assert_eq!(old.ngram_buckets, 0);
    }

    #[test]
    fn test_bag_of_words_shape() {
        let device = Device::flex();
        let model = BagOfWords::new(10, 4, 3, &device);
        assert_eq!(
            model.forward(Tensor::zeros([5, 10], &device)).dims(),
            [5, 3]
        );
    }
}
