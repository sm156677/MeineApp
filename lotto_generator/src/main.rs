use rand::seq::SliceRandom;
use rand::rng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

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

fn main() {
    let file_path = "lotto_combinations.json";

    // Lade alte Kombinationen
    let mut data = if Path::new(file_path).exists() {
        let content = fs::read_to_string(file_path).expect("Fehler beim Lesen der Datei");
        serde_json::from_str(&content).unwrap_or(LottoData {
            combinations: vec![],
        })
    } else {
        LottoData {
            combinations: vec![],
        }
    };

    // Erstelle ein HashSet für schnelle Überprüfung
    let mut existing: HashSet<Vec<u8>> = data.combinations.iter().cloned().collect();

    // Generiere eine neue Kombination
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

    // Füge zur Liste hinzu
    data.combinations.push(new_combo.clone());
    existing.insert(new_combo.clone());

    // Speichere zurück
    let json = serde_json::to_string_pretty(&data).expect("Fehler beim Serialisieren");
    fs::write(file_path, json).expect("Fehler beim Schreiben der Datei");

    // Gib die neue Kombination aus
    println!("Neue Lotto-Kombination: {:?}", new_combo);
}
