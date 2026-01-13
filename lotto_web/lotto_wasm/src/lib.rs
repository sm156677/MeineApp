use rand::seq::SliceRandom;
use rand::rng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[derive(Serialize, Deserialize, Debug)]
struct LottoData {
    combinations: Vec<Vec<u8>>,
}

fn is_valid_combo(combo: &Vec<u8>) -> bool {
    // Überprüfe auf aufeinanderfolgende Zahlen (mindestens 3 in Folge)
    for i in 0..combo.len() - 2 {
        if combo[i] + 1 == combo[i + 1] && combo[i + 1] + 1 == combo[i + 2] {
            return false;
        }
    }
    // Weitere Muster können hier hinzugefügt werden, z.B. für Geburtstage
    // Vermeide Kombinationen, die wie Geburtsdaten aussehen (z.B. alle Zahlen <=31 und bestimmte Muster)
    // Für Einfachheit: Vermeide, wenn alle Zahlen <=31 und es mehr als 3 Zahlen <=12 gibt
    let low_numbers = combo.iter().filter(|&&x| x <= 12).count();
    if combo.iter().all(|&x| x <= 31) && low_numbers > 3 {
        return false;
    }
    true
}

#[wasm_bindgen]
pub fn generate_lotto_combo(existing_json: &str) -> String {
    // Parse existing combinations
    let mut data: LottoData = if existing_json.is_empty() {
        LottoData { combinations: vec![] }
    } else {
        serde_json::from_str(existing_json).unwrap_or(LottoData { combinations: vec![] })
    };

    let mut existing: HashSet<Vec<u8>> = data.combinations.iter().cloned().collect();

    // Generate new combo
    let mut rng = rng();
    let mut new_combo: Vec<u8>;
    loop {
        let mut numbers: Vec<u8> = (1..=49).collect();
        numbers.shuffle(&mut rng);
        new_combo = numbers.into_iter().take(6).collect();
        new_combo.sort();
        if !existing.contains(&new_combo) && is_valid_combo(&new_combo) {
            break;
        }
    }

    // Add to list
    data.combinations.push(new_combo.clone());

    // Return updated JSON
    serde_json::to_string(&data).unwrap()
}

#[wasm_bindgen]
pub fn get_last_combo(existing_json: &str) -> Vec<u8> {
    let data: LottoData = serde_json::from_str(existing_json).unwrap_or(LottoData { combinations: vec![] });
    data.combinations.last().cloned().unwrap_or(vec![])
}
