# Lottozahlengenerator

Dieses Rust-Programm generiert zufällige Lottozahl-Kombinationen (6 aus 49) und speichert alle generierten Kombinationen in einer JSON-Datei, um Duplikate zu vermeiden. Es vermeidet auch unerwünschte Muster wie Zahlenreihen und potenzielle Geburtsdaten.

## Funktionen

- Generiert eine neue, einzigartige Lotto-Kombination bei jedem Lauf.
- Speichert alle bisherigen Kombinationen in `lotto_combinations.json`.
- Verwendet Zufallszahlen, um sicherzustellen, dass keine Wiederholungen auftreten.
- Vermeidet Zahlenreihen (mindestens 3 aufeinanderfolgende Zahlen).
- Vermeidet Kombinationen, die wie Geburtsdaten aussehen (z.B. viele niedrige Zahlen).

## Verwendung

1. Stelle sicher, dass Rust und Cargo installiert sind.
2. Klone oder navigiere in das Projektverzeichnis.
3. Führe `cargo run` aus, um eine neue Kombination zu generieren.

Die neue Kombination wird in der Konsole ausgegeben, und alle Kombinationen werden in der Datei gespeichert.

## Abhängigkeiten

- `rand`: Für Zufallszahlengenerierung.
- `serde` und `serde_json`: Für Serialisierung der Daten in JSON.