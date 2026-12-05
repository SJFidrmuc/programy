# barcode-gen

Generátor QR kódu a PDF417 z textu nebo souboru (Rust + egui).

- vstup: vložený text, vybraný soubor z disku nebo soubor přetažený do okna
- nastavení: oprava chyb, počet sloupců PDF417, velikost modulu, tichá zóna
- export: PNG, JPEG, BMP, SVG, kopírování do schránky

Spuštění: `cargo run --release`
Testy (round-trip kódování/dekódování): `cargo test --release`
