# Tamagoči

Virtuální mazlíček pro počítač podle pravidel prvního Tamagoči z roku 1996. Grafika, postavy i zvuky jsou vlastní, takže hra nevyužívá žádná data ani obrázky z originálu. Aplikace je napsaná v Rustu (egui / eframe), běží ve Windows, Linuxu i macOS a nepotřebuje žádné další soubory.

Postavičky jsou kreslené vektorově (vyhlazené tvary, stínování, animace), takže vypadají ostře v libovolné velikosti okna.

## Spuštění

```
cd tamagoci
cargo run --release
```

Hotové binárky pro Windows, Linux a macOS vznikají v GitHub Actions (artefakty workflow `tamagoci`).

## Ovládání

| Tlačítko | Klávesa | Co dělá |
|---|---|---|
| Jídlo | `1` | doplní srdíčko hladu, přidá váhu |
| Svačina | `2` | doplní srdíčko štěstí, přidá víc váhy; příliš mnoho sladkostí způsobí nemoc |
| Hra | `3` | pět kol „doleva / doprava“, tři výhry přidají štěstí |
| Uklidit | `4` | uklidí hromádky; nechané hromádky způsobí nemoc |
| Léky | `5` | léčí nemoc (jedna až dvě dávky) |
| Zhasnout / Rozsvítit | `6` | světlo se dá zhasnout až ve spánku |
| Pokárat | `7` | odpověď na zbytečné pípání, zvyšuje disciplínu o 25 % |

Kliknutím na mazlíčka ho pohladíš. Bublina nad hlavou ukazuje, co chce (jídlo, útěchu, pokárání, léky).

## Rody a náhodné vejce

Každé nové vejce je náhodné: s šestinovou pravděpodobností klasické, jinak z jednoho z pěti nových rodů s úplně jinou stavbou těla. Každý rod má vejce, mládě, dítě, náctiletého a tři dospělé podoby podle péče (výborná, průměrná, zanedbaná).

| Rod | Vývoj | Dospělí (výborná / průměrná / zanedbaná) |
|---|---|---|
| Ptáčci | Pírko, Kuřátko, Skřivánek | Papoušek / Vrabec / Havran |
| Rybky | Plůdek, Rybička, Pstruh | Duhovka / Kapr / Piraňa |
| Roboti | Čip, Šroubek, Bolt | Android / Robotník / Šrot |
| Houbičky | Výhonek, Hříbek, Bedla | Muchomůrka / Pýchavka / Plíseň |
| Dráčci | Dráčátko, Ještěrka, Dráček | Drak / Wyvern / Bahňák |

Dospělý je „výborný“ do 2 chyb v péči a nejvýš 1 chyby v disciplíně, „průměrný“ do 5 chyb v péči a 3 v disciplíně, jinak „zanedbaný“. Každý rod má navíc skrytou podobu: výborný dospělý, který se bez jediné chyby v péči i disciplíně dožije 10 let, se promění v Fénixe, Zlatou rybku, Mistra Stroje, Kouzelnou houbu nebo Zlatého draka. Album má 48 postaviček a je rozdělené po rodech.

V levém horním rohu pokoje jsou hodiny hry s číslem dne a při zrychlení nebo pauze i značkou rychlosti (např. ×60).

## Zvuky

Všechny zvuky se generují přímo v programu (čtvercové a trojúhelníkové vlny, šum, jako pípání originálu), takže nejsou potřeba žádné zvukové soubory. Hraje se při jídle, svačině, léčení, uklízení, zhasnutí a rozsvícení, pohlazení, výsledcích minihry, vylíhnutí, vývoji do nové podoby, nemoci, uzdravení, hromádce, usínání, probuzení a smrti. Když mazlíček volá (nebo pípá bez důvodu), ozve se pípání každých pár sekund, dokud ho nevyřídíš. Při zrychlení nad 10× se hrají jen nejdůležitější zvuky (vylíhnutí, vývoj, smrt) a pípání je vypnuté.

V panelu Nastavení jde zvuk vypnout a nastavit hlasitost, volba se ukládá. Když počítač nemá zvukový výstup, hra běží dál beze zvuku. Na Linuxu je pro sestavení potřeba `libasound2-dev`.

## Pravidla

- Vejce se líhne 5 minut, mládě je po 65 minutách dítě. Jeden den odpovídá jednomu roku života. Ve 3 letech je z dítěte puberťák, v 6 letech dospělý.
- Hlad a štěstí mají po čtyřech srdíčkách. Když je jedno z nich prázdné, mazlíček volá. Pokud nezareaguješ do 15 minut, vznikne **chyba v péči**.
- Občas zapípá, i když nic nepotřebuje. Pokud ho nepokáráš do 15 minut, vznikne **chyba v disciplíně**.
- Spí od 22:00 do 7:00 herního času. Když se po půl hodině spánku svítí, je to chyba v péči.
- Ztráta zdraví a smrt: nemoc bez léčení (8 hodin), tři nemoci v jedné fázi, dlouhé zanedbání, přejedení sladkostmi u mláděte, nebo stáří.
- Hra běží v reálném čase. V nastavení lze rychlost zrychlit na 10×, 60× nebo 360×. Pokud je zapnuté „Hra běží i při zavřeném okně“, po spuštění se dožene až 24 herních hodin.
- Stav se ukládá každých 5 sekund do `save.json` ve složce `tamagoci` v konfiguračním adresáři (Windows: `%APPDATA%`, Linux: `~/.config`, macOS: `~/Library/Application Support`).

## Postavičky

Album v pravém panelu zapisuje všechny postavy, které jsi už vypěstoval. Album se zachovává při dalších generacích.

| Postava | Jak ji získat |
|---|---|
| Mládě, Dítě | základní vývoj |
| Kulaťák | dítě ve 3 letech, méně než 3 chyby v péči |
| Tlamoun | dítě ve 3 letech, 3 a více chyb v péči |
| Hvězdoň | Kulaťák v 6 letech bez jediné chyby |
| Moudřík | Kulaťák: do 2 chyb v péči, žádná chyba v disciplíně |
| Brýlák | Kulaťák: do 2 chyb v péči, jedna chyba v disciplíně |
| Maskáč | Kulaťák: do 2 chyb v péči, 2 a více chyb v disciplíně |
| Žrout | horší péče, do 1 chyby v disciplíně |
| Plazík | horší péče, 2 až 3 chyby v disciplíně |
| Šváb | horší péče, 4 až 5 chyb v disciplíně |
| Slimák | horší péče, 6 a více chyb v disciplíně |
| Stařešina (skrytá) | Hvězdoň nebo Moudřík bez jediné chyby, který se dožije 10 let |

Délky života dospělých postav se liší (Slimák 7 let, Hvězdoň 24 let, Stařešina 30 let). Postava, která se dožije stáří s nejvýš třemi chybami v péči, po sobě nechá vejce.

## Struktura

- `src/game.rs` – herní logika (jeden krok = jedna herní minuta), bez závislosti na grafice, s testy
- `src/art.rs` – vektorové kreslení postav
- `src/scene.rs` – pokoj, počasí, bubliny, hromádky, částice
- `src/sound.rs` – syntezátor zvukových efektů a přehrávání (`rodio`)
- `src/main.rs` – okno, ovládání, ukládání

Testy: `cargo test` (průběh celého života, vývoj, nemoci, ukládání, kreslení všech postav).
