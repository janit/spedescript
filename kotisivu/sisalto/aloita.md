SpedeScriptin saa käyntiin kolmella tavalla. Helpoin on olla asentamatta mitään.

## Selaimessa

Mene sivulle [Kokeile](#/kokeile), kirjoita ohjelma ja paina Aja. Mitään ei tarvitse asentaa, eikä mikään lähde koneeltasi minnekään: tulkki pyörii selaimessa.

## Kääntäjällä

Tarvitset C++-kääntäjän (C++11 tai uudempi) ja tiedoston [spedescriptlib.hpp](https://github.com/janit/spedescript/blob/master/spedescriptlib.hpp).

```
git clone https://github.com/janit/spedescript.git
cd spedescript
c++ -std=c++11 -I. esimerkit/uunoturhapuro.cpp -o uuno
./uuno
```

Oman ohjelman ensimmäinen rivi on `#include "spedescriptlib.hpp"`, ja tiedoston pääte on `.cpp`. Jos ohjelmassa on virhe, kääntäjä kertoo sen omalla tavallaan ja pitkästi.

## Tulkilla

Tarvitset [Rustin](https://www.rust-lang.org/tools/install).

```
git clone https://github.com/janit/spedescript.git
cd spedescript
cargo build --release
target/release/spede esimerkit/uunoturhapuro.cpp
```

Tulkki tarkistaa ohjelman ennen ajoa ja kertoo rivin, jolla on vikaa. Jos ohjelma ei ota loppuakseen, sen saa katkeamaan itsestään:

```
target/release/spede --askelia 1000000 ohjelma.cpp
```

## Ensimmäinen ohjelma

Tämä tulostaa kolme kertaa eheheh. Muuta lukua ja aja uudestaan.

```
#include "spedescriptlib.hpp"

suottaapi kertoja olla_vuan (3)

suottaapi olla
  aina_vuan (kertoja)
    tokasta ("eheheh\n")
    kertoja olla_vuan (vahentee (kertoja, 1))
  eheheh
eheheh
```

Seuraavaksi kannattaa katsoa [esimerkit](#/esimerkit) ja lukea [kielen kuvaus](#/kieli).

## Omalle sivulle

Tulkin saa mukaan omalle verkkosivulle kahdella tiedostolla, `spedescript.js` ja `spedescript.wasm`, jotka ovat kansiossa [web](https://github.com/janit/spedescript/tree/master/web).

```js
import { lataaSpede } from "./spedescript.js";

const spede = await lataaSpede();
const vastaus = spede.aja(ohjelma, { syote: "Härski Hartikainen\n" });
```

Vastauksen muoto on kuvattu kielen kuvauksen luvussa [Toteutukset](#/kieli/7-toteutukset).
