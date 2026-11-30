// Character n-grams: the pieces of a word (add-char-ngrams design).
//
// The vocabulary only knows words seen at least twice in training; every other word becomes the
// same `<word>` token, so "directories", "procs" and "zebras" look identical to the network. A
// person still sees the pieces of an unknown word. So, like fastText, each word is also
// represented by its 3- to 5-character pieces:
//
//   "procs" → "<procs>" → <pr pro roc ocs cs> <pro proc rocs ocs> <proc procs rocs>
//
// Each piece is hashed into one of `buckets` rows of a second embedding table, and the model
// adds the mean of those rows to the word's own embedding (model.rs). An unseen word then shares
// pieces, and so meaning, with words that were seen ("procs" with "processes").

use crate::vocab::{WORD, shape};

/// At most this many pieces per word. A word of L letters has 3L − 3 pieces (L of length 3,
/// L − 1 of length 4, L − 2 of length 5, counting the `<` `>` markers), so 24 covers every word
/// up to 9 letters; longer words keep their first 24, the shortest and most shared pieces.
pub const MAX_NGRAMS: usize = 24;
const MIN_N: usize = 3;
const MAX_N: usize = 5;

/// FNV-1a, 32-bit: a tiny, fixed hash. Written by hand because `std`'s default hasher is seeded
/// randomly in every process, which would give different buckets each run and make a saved
/// model useless. http://www.isthe.com/chongo/tech/comp/fnv/
pub fn fnv1a(bytes: &[u8]) -> u32 {
    let mut hash: u32 = 2_166_136_261; // offset basis
    for &byte in bytes {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(16_777_619); // FNV prime
    }
    hash
}

/// The bucket ids (1..=buckets; 0 is kept for "no piece") of `token`'s character n-grams, at most
/// `MAX_NGRAMS`. Empty when `buckets` is 0 (feature off) or the token is not word-shaped: paths,
/// file names, globs and numbers keep only their shape token, so the model cannot memorise the
/// spelling of the training slot values.
pub fn ngrams(token: &str, buckets: usize) -> Vec<u32> {
    if buckets == 0 || shape(token) != WORD {
        return Vec::new();
    }
    let marked: Vec<char> = format!("<{}>", token.to_lowercase()).chars().collect();
    let mut out = Vec::new();
    'lengths: for n in MIN_N..=MAX_N {
        for window in marked.windows(n) {
            if out.len() == MAX_NGRAMS {
                break 'lengths;
            }
            let piece: String = window.iter().collect();
            out.push(1 + fnv1a(piece.as_bytes()) % buckets as u32);
        }
    }
    out
}

/// `ngrams` padded with 0 to exactly `MAX_NGRAMS`, one fixed-size row per token for the tensors.
pub fn ngram_row(token: &str, buckets: usize) -> [u32; MAX_NGRAMS] {
    let mut row = [0; MAX_NGRAMS];
    for (slot, id) in row.iter_mut().zip(ngrams(token, buckets)) {
        *slot = id;
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces themselves, before hashing, for checking against the design.
    fn pieces(token: &str) -> Vec<String> {
        let marked: Vec<char> = format!("<{}>", token.to_lowercase()).chars().collect();
        (MIN_N..=MAX_N)
            .flat_map(|n| {
                marked
                    .windows(n)
                    .map(|w| w.iter().collect::<String>())
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    #[test]
    fn test_fnv1a_known_values() {
        assert_eq!(fnv1a(b""), 2_166_136_261);
        assert_eq!(fnv1a(b"a"), 3_826_002_220);
        assert_eq!(fnv1a(b"foobar"), 0xbf9c_f968);
    }

    #[test]
    fn test_pieces_of_procs() {
        assert_eq!(
            pieces("procs"),
            [
                "<pr", "pro", "roc", "ocs", "cs>", "<pro", "proc", "rocs", "ocs>", "<proc",
                "procs", "rocs>"
            ]
        );
        let expected: Vec<u32> = pieces("procs")
            .iter()
            .map(|p| 1 + fnv1a(p.as_bytes()) % 4096)
            .collect();
        assert_eq!(ngrams("procs", 4096), expected);
        // Case does not matter.
        assert_eq!(ngrams("PROCS", 4096), expected);
    }

    #[test]
    fn test_buckets_range_and_off() {
        for id in ngrams("directories", 7) {
            assert!((1..=7).contains(&id), "{id}");
        }
        assert!(ngrams("procs", 0).is_empty());
    }

    #[test]
    fn test_only_word_shaped_tokens() {
        for token in [
            "~/notes",
            "/var/log",
            "budget.xlsx",
            "*.txt",
            "8080",
            "1.2.3.4",
        ] {
            assert!(ngrams(token, 4096).is_empty(), "{token}");
        }
        assert!(!ngrams("spotify", 4096).is_empty());
    }

    #[test]
    fn test_characters_not_bytes_and_cap() {
        // "café" is 4 characters: 4 + 3 + 2 = 9 pieces, though "é" is two bytes.
        assert_eq!(ngrams("café", 4096).len(), 9);
        assert_eq!(ngrams("abcdefghi", 4096).len(), 24); // 9 letters: exactly the cap
        assert_eq!(ngrams("internationalisation", 4096).len(), MAX_NGRAMS);
        // Two letters: "<ab>" has 2 + 1 = 3 pieces.
        assert_eq!(ngrams("ab", 4096).len(), 3);
    }

    #[test]
    fn test_row_is_padded() {
        let row = ngram_row("ls", 4096);
        assert_eq!(row.iter().filter(|&&id| id > 0).count(), 3);
        assert_eq!(row[3..], [0; MAX_NGRAMS - 3]);
        assert_eq!(ngram_row("budget.xlsx", 4096), [0; MAX_NGRAMS]);
    }
}
