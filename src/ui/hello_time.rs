//! The greeting of the first page: its words and when each is written, stands and fades. Pure: tested on its own
//! (`[[test]] installer-hello`).

/// Language code, greeting, and the font that has its letters. The rest is written in Segoe Script.
pub(crate) const WORDS: [(&str, &str, &str); 14] = [
    ("fr", "Bonjour", SCRIPT),
    ("en", "Hello", SCRIPT),
    ("es", "Hola", SCRIPT),
    ("ja", "こんにちは", "Yu Gothic UI"),
    ("de", "Hallo", SCRIPT),
    ("pt", "Olá", SCRIPT),
    ("zh", "你好", "Microsoft YaHei UI"),
    ("ru", "Привет", SCRIPT),
    ("tr", "Merhaba", SCRIPT),
    ("ko", "안녕하세요", "Malgun Gothic"),
    ("pl", "Cześć", SCRIPT),
    ("uk", "Вітаю", SCRIPT),
    ("cs", "Ahoj", SCRIPT),
    ("ar", "مرحبا", "Segoe UI"),
];
pub(crate) const SCRIPT: &str = "Segoe Script";

const WRITE: u32 = 1300; // ms: the word appears from left to right
const STAND: u32 = 1500;
const FADE: u32 = 450;
const TURN: u32 = WRITE + STAND + FADE + 150;

/// What shows `ms` after the page opened, when the person's language is `own`: the word, how much of it is written and how
/// strong it is (0..1). Their language comes first, then the others in turn.
pub(crate) fn at(ms: u32, own: &str) -> (usize, f32, f32) {
    let first = WORDS.iter().position(|w| own.starts_with(w.0)).unwrap_or(1);
    let (turn, t) = ((ms / TURN) as usize, ms % TURN);
    let k = turn % WORDS.len();
    // the first word changes places with the one at the head of the list
    let word = if k == 0 { first } else if k == first { 0 } else { k };
    let fade = if t < WRITE + STAND { 1.0 } else { 1.0 - (t - WRITE - STAND) as f32 / FADE as f32 };
    (word, written(t), fade.max(0.0))
}

/// How much of a word is written after `ms`: quick in the middle, as a hand is.
pub(crate) fn written(ms: u32) -> f32 {
    let t = (ms as f32 / WRITE as f32).min(1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_own_language_greets_first_and_every_other_once() {
        for own in WORDS.map(|w| w.0) {
            let seen: Vec<usize> = (0..WORDS.len() as u32).map(|k| at(k * TURN + WRITE, own).0).collect();
            assert_eq!(WORDS[seen[0]].0, own);
            let mut all = seen.clone();
            all.sort_unstable();
            assert_eq!(all, (0..WORDS.len()).collect::<Vec<_>>());
        }
        assert_eq!((WORDS[at(0, "zh-TW").0].0, WORDS[at(0, "xx").0].0), ("zh", "en"));
    }

    #[test]
    fn a_word_is_written_stands_and_fades() {
        assert_eq!((at(0, "en").1, at(WRITE, "en").1, at(WRITE, "en").2), (0.0, 1.0, 1.0));
        assert_eq!(at(TURN - 1, "en").2, 0.0);
        assert!((1..WRITE / 50).all(|k| written(k * 50) >= written((k - 1) * 50)));
    }
}
