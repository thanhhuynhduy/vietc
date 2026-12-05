// SPDX-License-Identifier: MIT
//! Stdin-to-stdout collision filter for `scripts/enrich_lexicon.py`.
//! Prints each candidate lowercase ASCII word that does NOT collide with
//! `vietnamese.cm.dict` directly or via Telex recomposition.

use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line in stdin.lock().lines().map_while(Result::ok) {
        let word = line.trim();
        if word.len() < 4 || word.len() > 28 || !word.bytes().all(|b| b.is_ascii_lowercase()) {
            continue;
        }
        if dboard_engine::spelling::is_in_vietnamese_dictionary(word) {
            continue;
        }
        let composed = dboard_engine::telex::resolve_and_render(word);
        let collides_with_vn = composed != word
            && dboard_engine::spelling::is_valid_vietnamese_syllable(&composed)
            && dboard_engine::spelling::is_in_vietnamese_dictionary(&composed);
        if collides_with_vn {
            continue;
        }
        let _ = writeln!(out, "{word}");
    }
}
