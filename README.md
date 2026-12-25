# programy

Sbírka drobných programů. Každý program má vlastní složku, a pokud je třeba, i vlastní workflow v `.github/workflows/`.

## Přehled

| Program | Popis | Jazyk | Větev | Stav |
|---|---|---|---|---|
| [barcode-gen](../../tree/barcode-gen/barcode-gen) | Generátor QR kódu a PDF417 z textu nebo souboru, export do PNG, JPEG, BMP a SVG | Rust (egui) | `barcode-gen` | ve větvi, zatím nesloučeno do `main` |
| [tamagoci](../../tree/tamagoci/tamagoci) | Virtuální mazlíček podle pravidel prvního Tamagoči, vektorová grafika, 48 postaviček v 6 rodech a album | Rust (egui) | `tamagoci` | ve větvi, zatím nesloučeno do `main` |

## Postup

- Nový program vzniká ve vlastní větvi a složce, pojmenované stejně jako program.
- Po dokončení se větev slučuje do `main` pull requestem.
- Po sloučení se řádek v přehledu přepíše na odkaz do `main`.
