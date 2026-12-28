# Compatibility

Written by `ludii report` from what the checks have written. Do not edit it.

Each line is about one of the 1296 games of Ludii 1.3.14, with its first ruleset and options unless the column says otherwise. `unknown` means that nothing was run, or not everything that is needed. `compatibility.tsv` beside this file has the same table with the reasons and numbers.

Java's own random plays are at most 60 turns long for a game and 15 for an option or ruleset, and long plays at most 300. A play that was cut off there says nothing about the ending.

This table was written at commit `30a00948`. "Sources" says which engine a result is of.

## Summary

| Column | yes | no | unsupported | timeout | skipped | upstream failure | unknown | What yes means |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Java | 1296 | 0 | 0 | 0 | 0 | 0 | 0 | Ludii itself replays the recordings of the game, or plays it at random |
| Rust | 1296 | 0 | 0 | 0 | 0 | 0 | 0 | the engine on the Mac replays every recording of the game exactly |
| browser engine | 1296 | 0 | 0 | 0 | 0 | 0 | 0 | the engine as WASM opens the game |
| first position | 1296 | 0 | 0 | 0 | 0 | 0 | 0 | the first position is Java's, with every option and ruleset |
| every turn | 1296 | 0 | 0 | 0 | 0 | 0 | 0 | the recordings and Java's own random plays agree at every turn |
| endings | 1105 | 0 | 0 | 0 | 0 | 0 | 191 | a win and a natural end were compared, or cannot happen |
| long plays | 1295 | 0 | 0 | 1 | 0 | 0 | 0 | Java's plays of up to 300 turns agree |
| website | 1296 | 0 | 0 | 0 | 0 | 0 | 0 | the website plays every recording by touch and paints it, in each browser under Sources |
| Safari on iPhone | 0 | 0 | 0 | 0 | 0 | 0 | 1296 | the same in Safari on a real iPhone |
| iPhone simulator | 1296 | 0 | 0 | 0 | 0 | 0 | 0 | the iPhone app plays every recording by touch and paints it, in the simulator |
| iPhone | 0 | 0 | 0 | 0 | 0 | 0 | 1296 | the same on a real iPhone |
| computer | 1295 | 0 | 1 | 0 | 0 | 0 | 0 | the computer opponent makes legal moves in time |

## Sources

| File | What its first line says |
| --- | --- |
| `computer.tsv` | game, result, moves made, times it won at once, times it stopped the next player, turns with secrets, milliseconds until it chose, milliseconds of the longest step. Engine eaaf1a9e |
| `games.tsv` |  |
| `endings.tsv` |  |
| `plays.tsv` | game, choice, seed, most turns, turns compared, how the play stopped, result, engine |
| `records.tsv` | game, choice, seed, most turns, turns compared, how the play stopped, result. Engine eaaf1a9e |
| `report-ios.jsonl` | {"format":2,"tests":"180637238a50248a","build":"cbbc5c160b32ac27"} |
| `report-wasm.jsonl` | {"format":2,"tests":"180637238a50248a","build":"802b5cd7422e48f0"} |
| `report-web-chromium.jsonl` | {"format":2,"tests":"180637238a50248a","build":"296885b2b76f","browser":"chromium"} |
| `score.tsv` | game, compile, start, match, display, touch. Engine eaaf1a9e |

## Games

| Game | Java | Rust | browser engine | first position | every turn | endings | long plays | website | Safari on iPhone | iPhone simulator | iPhone | computer |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| board/hunt/Adugo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Asalto | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Bagh Bandi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Bagh Batti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Bagh Guti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Bagha Guti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Baghchal | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Bam Blang Beh Khla | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Bouge Shodra | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Cercar La Liebre | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Coyote | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Demala Diviyan Keliya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Diviyan Keliya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/El Cazador | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/hunt/El Perro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/El Zorro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Fox and Geese | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Gala (Buginese) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Gala | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Gasetavl (Gedved) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Gasetavl | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Gioco dell'Orso | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Go with the Floe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Haretavl | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Hat Diviyan Keliya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Huli-Mane Ata | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Hund efter Hare (Thy) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Hund efter Hare (Vendsyssel) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Hyvn aetter Hare | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Janes Soppi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Jeu Militaire | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Jeu de Renard (Two Foxes) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Jeu de Renard | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Jeu du Renard et de la Poule | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Juroku Musashi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Kaooa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Ko-app-paw-na | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Komikan | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Koti Keliya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Kulaochal | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/La Liebre Perseguida | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/La Yagua | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Len Cua Kin Ngoa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Ludus Coriovalli | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Main Tapak Empat | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Manu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Mao Naga Tiger Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Merimueng-rimueng-do | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Merimueng-rimueng | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Musinaykahwhanmetowaywin | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Mysore Tiger Game (Three Tigers) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Mysore Tiger Game (Two Tigers) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Mysore Tiger Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Neg Tugal Tuux | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Nuktagaq | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Orissa Tiger Game (Four Tigers) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Orissa Tiger Game (One Tiger) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Pon Chochotl | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Pulijudamu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Refskak | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Renard et les Poules | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Rimau-Rimau (One Tiger) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Rimau-Rimau (Two Tigers) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Rimoe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Sher Bakar | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Sher Bakr | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Shi Liu Kan Tsiang Kun | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Shui Yen Ho-Shang | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Sumi Naga Game (Hunt) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Three Musketeers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/To Kinegi tou Lagou | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Uxrijn Ever | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Wolf and Sheep | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Wolf und Schaaf | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Yaguarete Kora | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/hunt/Yeung Luk Sz' Kon Tseung Kwan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/20 Squares | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/58 Holes | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Ashta-kashte | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Ashtapada | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Asi Keliya | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Atom | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Backgammon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Baralie | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Bargese | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Barjis | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Buffa de Baldrac | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Cab e Quinal | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Chaupar | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Contrare Puff | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Doblet | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Dodgem | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Dubblets | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/El Mundo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Emperador | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Fallas | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Fevga | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Frangieh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Garanguet | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Ghingskoot | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Grand Trictrac | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Had | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Imperial | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Jacquet de Versailles | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Jacquet | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Julbahar | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Kawade Kelia | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Ketch-Dolt | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Kints | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Kiz Tavlasi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Knossos Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Kolica Atarakua | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Kotra | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Lange Puff | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Laquet | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Len Doat | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Los Doze Canes | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Ludus Anglicorum | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Ludus Lombardorum | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Mahbouseh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Medio Emperador | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Mughrabieh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Myles | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Nama | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Nard | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Nyout | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Ofanfelling | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Pachesi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Pachih | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Pachisi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Pagade Kayi Ata (Sixteen-handed) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Pahada Keliya | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Pancha Keliya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Panchi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Pareia de Entrada | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Paumecary | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Petol | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Piprjall | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Plakoto | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Portes | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Provincial | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Quinze Tablas | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Romavoa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Royal Game of Ur | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Schuster | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Senet | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Seys Dos y As | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Sokkattan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Ssang-Ryouk | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Svensk Bradspel | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Tables Rabbatuees | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Tavli | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Tawula | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Tayam Sonalu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Thaayam | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Todas Tablas | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Tokkadille | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Tsun K'i | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Tugi-Epfe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Uturu Uturu Kaida | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Verquere | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/XII Scripta | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/escape/Yahoudieh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Agon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Aralzaa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Bajr | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Barca | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Camelot | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Cascades | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Chinese Checkers | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Conspirateurs | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Gadis | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Grasshopper | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Halma | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Lelac | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/O-Pat-Kono | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Salta | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Shanzak Kammar | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Suffragetto | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Tablan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/fill/Tandems | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Aboyne | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Aime | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Archimedes | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Arimaa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Ashere | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Bison | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Bombardment | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/BreakBeer | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Breakthrough | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Celticator | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Center | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Chong (Sakhalin) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Chonpa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Diaballik | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/EinStein Wurfelt Nicht | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Es-Sig | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Fianco | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Football Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Gauntlet | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Gavalata | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Geister | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Gyan Chaupar | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/India | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Ishighan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Jeson Mor | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Jungle | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Kawasukuts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/King's Valley | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Knightthrough | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Kos | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Li'b el-Merafib | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Main Pacheh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Murus Gallicus | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Nebakuthana | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Neutron | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Owasokotz | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Paradis | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Pasit | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Patol | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Pente Grammai | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Pylos | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Quoridor | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Reach Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Santorini | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Saturankam | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Set Dilth' | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Setichch | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Shing Quon Tu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Sig (El Oued) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Sig wa Duqqan (Houmt Taourit) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Sig wa Duqqan (Houmt al-Arbah) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Siga (Sri Lanka) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Sik | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Siryu (Race) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Sneakthrough | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Spinimax | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Squadro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Stairs | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Tamman | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Tasholiwe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Thales | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/The Pawn Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/There and Back | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Tourne-Case | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Tri EinStein Wurfelt Nicht | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Tsaydithl | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Zohn Ahl | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/reach/Zonesh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/score/Competitive 2048 | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/score/Diagonals | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/score/Los Escaques | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/score/Momentum | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/score/Pasa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/race/score/Splastwo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Bao Ki Arabu (Zanzibar 1) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Bao Ki Arabu (Zanzibar 2) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Bao Kiswahili (DR Congo) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Bao Kiswahili (East Africa) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Bao | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Chiana wa Bwalo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Chiana wa Kunja | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Chisolo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Choro (Acholi) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Choro (Lango) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Dongjintian (Four Players) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Hawalis | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Hus (Damara) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Hus (Nama) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Ikibuguzo (Opening 1) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Ikibuguzo (Opening 2) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Isolo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Katra Boaoaka | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Katra | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Katro Bevohoka | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Kisolo (Lali) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Kisolo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Kubuguza | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Lisolo | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Lobudok | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Makonn | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Mangola | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Mefuvha | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Misoro Tsoro (Additional Capture) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Misoro Tsoro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Moruba | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Msuwa wa Kunja | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Msuwa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Musoro Tsoro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Muvalavala (Luena) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Muvalavala (Quioco) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Mwambulula | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Mweiso | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Mwendo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Mweso | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Namudilakunze | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Nchayo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Nchuwa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Ngolo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Ngulungu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Njombwa (One Counter) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Njombwa (Two Counters) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Njombwa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Nsolo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Nsumbi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Otep | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Owela (Benguela) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Pereauni | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Quela | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Quendo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Quiela | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Ryakati | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Spreta | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Sute | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Tchela | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Tshuba | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Tsoro (Additional Capture) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Tsoro (Baia) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Tsoro (Reentered Captures) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/four_rows/Tsoro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/other/Cirgol | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/other/Katro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/other/Mbelele | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/other/Okwe (Achalla) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/other/Pic | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/other/Sat Gol | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/other/Sowing | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/three_rows/Abalala'e | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/three_rows/Gabata (Adowa) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/three_rows/Gabata (Aksum) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/three_rows/Rab'e | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/three_rows/Selus (Massawa) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/three_rows/Selus | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/three_rows/The Concentration Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Adi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Adidada | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Adjiboto | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Ako Okwe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Altiev | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Andada | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Andot | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Aw-li On-nam Ot-tjin | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Awagagae | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Awari | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Azigo | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Baqura | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Bay Khom | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Bechi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Bosh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Boukerourou | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Buqruru | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Ceelkoqyuqkoqiji | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Chongka' | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Chonka | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Chungcajon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Dabuda | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Daramuti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Das Bohnenspiel | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Deka | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Dongjintian | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Duene | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/En Gehe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/English Wari (St. Lucia) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Enindji | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Erherhe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/FairKalah | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Fergen Gobale | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Foji | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Fondji | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/French Wari | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gabata (Adegrat) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gabata (Ansaba) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gabata (Ghinda) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gabata (Oromo) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gabata (Shoa I) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gabata (Shoa and Adegrat) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gabata (Wuqro) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Galatjang | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gamacha (Nobility) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gamacha | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Gifia | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Halusa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Hoyito | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Hufesay | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/I Pere | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/I | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Intotoi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Iyogh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/J'erin | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/J'odu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Jimafesosh | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Kalah | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Kanji Guti | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Kapana Bona | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Kara | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Katrayo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Kay | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Khrour | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Khutka Boia | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Kiuthi | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Koro | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Kotu Baendum | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Kpo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/La'b Akila | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Lam Waladach | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Lamosh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Laomuzhu | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Leyla Gobale (Gabradarre) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Leyla Gobale (Somaliland) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Leyla | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Li'b al-'Aqil | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Li'b al-Ghashim | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Lontu-Holo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Luuth | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Main Chongkak | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Mangala (Bedouin) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Mangala (Suez) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Mangala (Turkey) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Mank | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Mankala | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Mawkar Katiya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Meusueb | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Mewegae | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Mewelad | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Motiq | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Ntyenge | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/O An Quan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Obridje | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Okwe (Nigeria) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Omangunta Peeta | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Oure Ngat | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Ovalhu | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Oware | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Pachgarhwa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Pallankuli | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Papan Dakon | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Puhulmutu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Qelat (Beni Amir-Mensa) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Qelat | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Raja Pasu Mandiri | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Rio Kadalis | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Shono | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Sonka | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Sungka | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Tap Urdy | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Tapata | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Ti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Toguz Kumalak | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Tuz | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Um el Banat | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Um el Tuweisat | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Um el-Bagara | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Um el-Bil | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Unnee Tugalluulax | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Uril | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Uthi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Vai Lung Thlan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Wa'ache Waledat | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Walak-Pussa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Wari | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Waurie | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Whyo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Woli | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Wore | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Wouri | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Yovodi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Yovodji | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/sow/two_rows/Yucebao | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/4 Squared | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Agapi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Amazons | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Bamboo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Banqi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Blue Nile | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Claustro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Co Chan Cho | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Col | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Cram | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Do Guti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Dodo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Domineering | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Dorvon Cag | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Duidoku | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Epoxy | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Ex Nihilo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/First Attack | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Forge | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Game of Dwarfs | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Garrisons | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Gopher | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Gurvan Xudag | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Hex Amazons | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Ho-Bag Gonu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Isolation | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Janes Soppi (Symmetrical) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Jostle | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/L Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Lewthwaite's Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Madelinette | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Migration | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Mu Torere | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/NoGo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Orthokon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Oumoul Kono | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Overflow | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Pathway | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Pentomino | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Pong Hau K'i | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Quantum Leap | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Ratio | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Root | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Roots | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Shred | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Shut Off His Lights | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Slimetrail | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Snailtrail | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Snort | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Snowpaque | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Spots | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Susan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/T'uk T'uk | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/TacTix | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Temeen Tavag | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Toads and Frogs | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Tron | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Tugul Shodra | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Un | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/blocking/Wong | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/00'Y' | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Abak | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Atoll | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Bide | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Bipartisan Y | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Bipod | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Chameleon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Coil | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/ConHex | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Cross | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Crossway | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Defector Y | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Diagonal Hex | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/DuploHex | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Esa Hex | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Fractal | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Gale | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Gonnect | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Gyre | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Havannah | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Hex | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Madrod | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Master Y | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Nex | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Onyx | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Pippinzip (Zipline variant) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Pippinzip | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Resolve | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Scaffold | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Spaji | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Span | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Spire | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Sponnect | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Spought | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Tabu Y | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Tara | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Three-Player Hex | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Trax | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Troll | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Unlur | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Weave | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Y (Hex) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/connection/Y | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Abande | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Abrobad | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Adere | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Bounce | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Brain Coral | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Brood | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Catchup | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Elea | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Feed the Ducks | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Groups | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Gygoreg | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Hermit | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Lines of Action | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Make Muster | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Manalath | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Manifold | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Meridians | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Mono | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Odd | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Omega | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Omny | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Product | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/RootZone | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Sibling | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Signum | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Spaiji | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Spao | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Speedo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Spice | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Symple | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Taiji | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Vigilance | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/group/Yoin | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/3 6 9 | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/3D Tic-Tac-Toe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/A Simple Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Achi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Agilidade | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Akidada | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/All Queens Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Alquerque de Tres | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Altan Xaraacaj | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Andantino | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Aqrad | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Bolotudu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Boop | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Bravalath | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Broken Line | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Callanish | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Centrifugal Force | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Centripetal Force | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Complica | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Connect Four | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Connect6 | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/CustAndantino | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Dai Hasami Shogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Dala | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Dara | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Dig Dig | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Djara-Badakh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Dra | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Driesticken | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Dris at-Talata | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Engijn Zirge | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Epelle | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Fanorona Telo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Fart (5x5) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Fart (7x7) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Fettas | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Fivalath | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Five Men's Morris | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Gekitai | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Gobblet Gobblers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Gomoku | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Gurgaldaj | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Jeson Zam | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Kassle | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Katsela | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Keryo-Pente | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Ketatu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/La Chascona | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Les Pendus | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Liu Tsi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Marelle Quadruple | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Marelle Triple | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Mbenga Alignment Game | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Millieu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Minefield | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Mlabalaba | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Morabaraba | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Moxie | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Mulabalaba | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Mylna | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Nao Guti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Nerenchi Keliya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Neutreeko | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Ngre E E | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Ngrin | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Nine Holes | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Nine Men's Morris | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Niranchy | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Notakto | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Nzengue (Small) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Order and Chaos | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Pentago | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Pentalath | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Pente | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Picaria | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Plotto | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Pushing Me XO | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Quarto | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Queen's Four | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Quixo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Ring | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Ringo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Roll-Ing to Four | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Round Merels | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Sam K'i | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/San-Noku-Narabe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Score Four | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Selbia | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Shah | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Shisima | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Shiva | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Six Insect Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Six Men's Morris | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Six-Penny Madell | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Spaniel | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Sparro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Spava | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Splade | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Splice | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Spline+ | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Spline | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Spree | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Squava | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Sujjua | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Symbol S.2 | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/T'mbl | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Taktik | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tant Fant | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tapatan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tauru | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tavan Tal | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Teeko | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Three Men's Morris | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tic Tactics | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tic-Tac-Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tic-Tac-Die | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tic-Tac-Four | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tic-Tac-Mo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tic-Tac-Toe Misere | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tic-Tac-Toe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Traffic Lights | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Trianon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Triodi (Chios) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Triodi (Diagonal) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Triodi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tsoro Yemutatu (Triangle) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tsoro Yemutatu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tsoro Yemutwelve | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tuk Tak | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Tule Paid | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Twelve Men's Morris | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Ultimate Tic-Tac-Toe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Unfair | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Vertiges | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Wali | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Wari (Alignment) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Winkers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Wure Dune | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Xanan Zirge | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Xonin Shatar (Complex) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Xonin Shatar (Simple) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Yavalade | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Yavalanchor | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Yavalath | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Yavalax | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/line/Zurgaan Tal | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/pattern/Archworm | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/pattern/Azteka | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/pattern/Diamond | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/pattern/Hexade | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/pattern/Kensington | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/pattern/Quantik | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/pattern/Spyramid | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/pattern/Upper Hand | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Atari Go | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Ataxx | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/BlooGo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Bug | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Can The Sardines | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Cavity | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Chucka | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Compart | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Dorvolz | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Flower Shop | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Flume | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Go | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Goats Wintering | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/HexGo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/HexTrike | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Infuse | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Inkblots | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Lava | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Lifeline | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Lotus | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/MacBeth | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Mig Mang | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Mity | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/One-Eyed Go | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Paintbucket | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Paintscape | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Patok | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Phantom Go | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Pula | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Pyrga | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Quathaxx | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Redstone | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Refugia | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Residuel | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Reversi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Rolit | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Spargo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Spirit | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Spodd | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Sprite | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Stargazers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/SupplierSabotage | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/SupplyChains | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Trike | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Tumbleweed | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Verge | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Virus | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Walking Dots | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/space/territory/Weiqi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Alea Evangelii | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/AlmaTafl | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/ArdRi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Awithlaknakwe | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Bizingo | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Boseog Gonu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Brandub | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Breakthru | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Castello | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/El-Mthaltha | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Gundru | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/HeXentafl | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Hnefatafl | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Khamousiyya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Kharebga (5x5) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Kharebga (7x7) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Ludus Latrunculorum | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Maak Yek | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Poprad Game | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Sabou'iyya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Seega | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Shantarad | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Tablut | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/custodial/Tawlbwrdd | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/direction/linear/Fanorona | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/direction/linear/Vela | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/direction/push/Shobu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Alquerkonane | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/American Pool Checkers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Bashni | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Brazilian Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Canadian Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Coc-Inbert | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Dam | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Dama (Italy) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Dama (Philippines) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Damas | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Damenspiel | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Damspel | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Diagonal Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Doov | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Dum Blas | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/English Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Frisian Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Guerrilla Checkers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/International Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Jekab | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Lasca | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Main Dam | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Makvoer | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Maleys | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Moo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Pleasant Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Seesaw Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Shashki | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/The Babylonian | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/diagonal/Unnamed Dutch Draughts Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Ahtarah Guti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Alquerque | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Awithlaknan Mosona | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Bara Guti (Bihar) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Bara Guti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Bis Gutiya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Buudal | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Challis Ghutia (Titagarh) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Claim Jumpers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Crand | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Dablot Prejjesne | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Dam (Singapore) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Dam Hariman | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Dama (Alquerque) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Dash Guti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Egara Guti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Ethiopian Capture Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Felli | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Fetach | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Game of Solomon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Gol Ekuish | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Hewakam Keliya | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Kaua Dorki | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Kharbaga | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Kharberg | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Kolowis Awithlaknannai | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Kotu Ellima | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/La Dama | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Lam Pusri | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Lau Kata Kati | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Meurimueng-rimueng Peuet Ploh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Mogul Putt'han | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Mughal Pathan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Nei-Pat-Kono | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Padaivettu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Pam Pait | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Pasang | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Peralikatuma | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Permainan-Tabal | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Pretwa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Ram Tir | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Ratti-Chitti-Bakri | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Satoel | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Spoing | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Sumi Naga Game (War) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Tavelspel | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Terhuchu (Small) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Terhuchu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Throngs | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Tsukkalavde | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Tuknanavuhpi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/lines/Zamma | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Cage | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Caturvimsatikosthakatmiki Krida | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Challis Ghutia | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Chameleons | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Choko | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Dama (Comoros) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Dama (Kenya) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Dama | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Fenix | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/HexDame | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Jumping Beans | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Kanguruh | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Konane | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Koruboddo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Laram Wali | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Leap Frog | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Louis XVI | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Mraha wa Bwe | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Natt Klab ash-Shawk | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Omnidirectional Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Queah Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Seesaw | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/T'oki | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Tablo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Tama | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Tides | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Tre Guti | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Xarajlt | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Yote | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Zuz Mel (5x5) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/leaping/orthogonal/Zuz Mel (7x7) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Chandaraki | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Chatrang | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Chatur | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Chaturanga (12x12) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Chaturanga (14x14) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Chaturanga (Kridakausalya 14x14) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Chaturanga (Kridakausalya) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Chaturanga (al-Adli) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Chaturanga | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Cittabhramanrpasya Khelanam | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Hindustani Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Krida Buddhibalasrita | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Main Chator (Batak) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Main Chator (Selangor) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Main Chator | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Mak Ruk | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Ouk Chatrang | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Parsi Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Persian Chess with a Queen | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Qatranj | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Rumi Shatranj | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Santaraj | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Sarvatobhadra | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Saxun | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shataranja | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatr ikh Padan | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj (12x12) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj (14x14) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj (Algeria) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj (Iraq) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj (Turkey) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj Diwana Shah | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj al-Husun | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj al-Kabir | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj al-Mustatila | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj ar-Rumiya | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj at-Tamma | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatranj | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shatren | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Shodra | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Sittuyin | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Tepong | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chaturanga/Tsatsarandi | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/1D Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Acedrex (Alfonso) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Acedrex de los Cuatros Tiempos | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Alice Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Amazon Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Atomic Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Beirut Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Brusky Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Chessence | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Chex | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Currierspiel | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Cylinder Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/De Vasa Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Dice Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Double Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Dragonchess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Fischer Random Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Forcado | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Four-Player Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Glinski Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Grande Acedrex | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Half Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Horde Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Korkserschach | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Kriegspiel (Chess) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Level Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Lombard Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Long Assize | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Loop Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Los Alamos Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Maharajah Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/McCooey Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Medieval Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Mini Hexchess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Nodal Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Official Football Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Omega Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Phase Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Promotion Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Quick Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Russian Fortress Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Scachs | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Schachzabel | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Shafran Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Shakhmaty | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Shatera | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Short Assize | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Social Distance Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Spartan Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Starchess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Stratomic | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Symmetric Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Ultimate Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Unachess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Viking Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Wellisch Chess | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/chess/Welschschach | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Chu Seireigi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Dai Seireigi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Dice Shogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Hasami Shogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Hexshogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Kyoto Shogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Minishogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Seireigi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Shogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Tai Shogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Taikyoku Shogi | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Tenjiku Shogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Tobi Shogi | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Unashogi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/shogi/Yonin Seireigi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/xiangqi/Janggi | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/xiangqi/Loop Xiangqi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/xiangqi/Manzhouqi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/xiangqi/MiniXiangqi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/xiangqi/Qi Guo Xiangxi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/xiangqi/Xiang Hex | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/checkmate/xiangqi/Xiangqi | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/A K'aak'il | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Ad elta stelpur | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Addi Kul | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Aj Sakakil | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Aj Sayil | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Aj Sina'anil | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Aj T'iwil | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Annuvin | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Apocalypse | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/At-Tab wa-d-Dukk | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Awangdu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Barbarian | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Battleships | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Bheri Bakhri | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Boolik | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Boxijn Barildaan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Bul | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Catapult | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Chaturaji | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Chukaray | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Crusade | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Daldos | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Daldosa | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Deleb | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Diagonals (2002) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Fang | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Fission | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Four-Player Chaturanga (al-Biruni) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Icebreaker | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Issiren | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Ja-Jeon-Geo-Gonu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/KiKiBunBun | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Kioz | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Kiust Oyun | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Los Palos | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Mapuche Game | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Mehen | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/MensaSpiel | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/NotChess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Oust | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Puluc | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Quad Wrangle | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Rampart | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Sahkku | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Sig (El Oued Capture) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Sig (Mauritania) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Sig (Mzab) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Sig (Tidikelt) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Sig (Tozeur) | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Sig (Western Sahara) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Sijat El Taba | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Siryu (War) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Skirmish (GDL) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Surakarta | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Sweep Burrow | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Tab | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Tablas Astronomias | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Tank Tactics | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Tibetan Jiuqi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Toono | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Triad | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Triple Tangle | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Udat Pagada | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/all/Zola | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Cannon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Capture the Queen | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/King And Courtesan | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Kriegsspiel | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/L'attaque | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Let's Catch the Lion | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Lielow | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Mini Wars | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Monkey Queen | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Ploy | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Rithmomachia | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Shogun | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/eliminate/target/Vanguard | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/stalemate/Clobber | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/stalemate/Press Ups | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| board/war/replacement/stalemate/Workers and Soldiers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| dominoes/Block | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Adhesion | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Affinage | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Allemande | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Astralesce and Constellation | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Branching Coral | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Breakback | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| experimental/Breakthrough Checkers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Breakthrough Chess | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Chains of Thought | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Conflagration and Keep-a-riding | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Dogtown Clans | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Don't Mosey and The Last Scavenger | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Double-Move Situ | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Double-Run Stone | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Ecosys | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Equi Game System | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Faraday | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Flowers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Freeze Frenzy | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Goldilocks Stones | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Greater Even Loss | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Greater Loss | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Greater | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Greatest Loss | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Havabu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Hexifact | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/HopThrough | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Hops-a-Daisy Generalized | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Hordes Realm | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Morpharaoh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Mutant Y^3 | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/N-Mesh | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Netted | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/OffShore | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Or Thella | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Parry | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Polypods | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Rabbit Warrens | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| experimental/Rascals | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Skirt | yes | yes | yes | yes | yes | yes | timeout | yes | unknown | yes | unknown | yes |
| experimental/SnipSnip | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Sprout-R-Out | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Squish | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Tennessee Waltz | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/The SmallHolder | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Tri-It-Out | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Unlace | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Veloop (Hex) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Veloop (Square) | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Watershed | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Wild Draughts | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Windflowers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Wrigglers Squared | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Wrigglers | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/YavaGo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/Zombego | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/Ciri Amber | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/CrossGeo | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/Ilpion | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/LastEdge | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/Line and Cross | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/Nedilmarth | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/Nein Ari | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/OddEvenTree | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/Onek Rong | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/Oriath | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/Radran | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/SpanRups | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| experimental/graph_theory/Windir | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/Aksadyuta | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/Iterated Prisoners Dilemma | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/Mastermind | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/So Long Sucker | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/CoDi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/Contagion | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/Crossline | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/DisPath | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/Dots and Boxes | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/Hackenbush | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/Hamiltonian Maze | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| math/graph/Icosian | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| math/graph/MaxMatch | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/Sim | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/Two-Colour | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/graph/Wagner | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/hand/Chopsticks | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/hand/Morra | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/hand/Rock-Paper-Scissors | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| math/nim/Chomp | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/nim/Fibonacci Nim | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| math/nim/Nim | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Anti-Knight Sudoku | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Fill A Pix | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Futoshiki | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Hoshi | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Kakuro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Killer Sudoku | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Latin Square | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Magic Hexagon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Magic Square | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/N Queens | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Samurai Sudoku | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Slitherlink | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Squaro | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Sudoku Mine | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Sudoku X | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Sudoku | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Sujiken | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Takuzu | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/deduction/Tridoku | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/2048 | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/BoxOff | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Buttons And Lights | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Chase | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Chess Puzzle | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Chuka | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Insanity | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Jiu Zi Xian Qi | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Knight's Tour | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Labirintus | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Lam Turki | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Lights Out | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Mawryngkneng Solitaire Game | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Maze | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Minesweeper | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Monty Hall Problem | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Morpion Solitaire | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/N Puzzles | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Nao Gutiya Baithaneka | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Peg Solitaire | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Pentalpha | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Safe Passage | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Shisen-Sho | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Shogi Puzzle | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Spalone | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Spuzzle | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Tchoukaillon | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Theseus and the Minotaur | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Tower of Hanoi | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | yes |
| puzzle/planning/Wumpus World | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| simulation/Game of Life | yes | yes | yes | yes | yes | unknown | yes | yes | unknown | yes | unknown | unsupported |
| subgame/race/escape/GrandTrictracSubgame | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| subgame/race/escape/JulbaharSubgame | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| subgame/race/escape/MahbousehSubgame | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
| subgame/race/escape/MughrabiehSubgame | yes | yes | yes | yes | yes | yes | yes | yes | unknown | yes | unknown | yes |
