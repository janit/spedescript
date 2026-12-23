
# SpedeScript ohjelmointikieli

Jo edesmenneen suurmiehen, [Pertti Olavi "Spede" Pasasen](https://en.wikipedia.org/wiki/Spede_Pasanen) ja alitajuisesti [ArnoldC](http://lhartikk.github.io/ArnoldC/):n innoittama mullistava ohjelmointikieli:

>> Ensimmäinen ohjelmointikieli jossa koodin oikeellisuus ei ole ohjelmoijan vaan kääntäjän vastuulla! <sup>*</sup>

Toistaiseksi aika raakile koska ei ole a) osaamista b) aikaa c) kiinnostusta viedä tätä eteenpäin. Jos itselläsi on viljalti aikaa ja kiinnostusta niin vie ihmeessä eteenpäin. Osaamisella ei niin väliä, ei toki haittaakaan. Forkkaa tai jotain.

Kielen ydinajatus on että se on helppo oppia, koska niin paljon hoituu samoilla keywordeilla - ei tarvitse käyttää aikaa niiden muisteluun. SpedeScript sopii erinomaisesti savolaisen koulukunnan mukaisen arkkitehtuurin omaavien kvanttitietokoneiden ohjelmointiin. Esimerkiksi tekoäly- ja lohkoketjutoteutuksiin se on omiaan ja on aito vaihtoehto [Microsoftin Q# -kielelle](https://docs.microsoft.com/en-us/quantum/quantum-qr-intro?view=qsharp-preview).

Versiosta 2.0 alkaen SpedeScript on Turing-täydellinen. Tätä ei kukaan pyytänyt, mutta suattaapi olla että joku tarvihtee.

## SpedeScript Esimerkki

```
#include "spedescriptlib.hpp"

suottaapi x olla_vuan (2)

suattaapi uuno_turhapuro olla_vuan ("Uuno")
suattaapi kauppaneuvos_tuura olla_vuan ("Tuura")

suottaapi olla
  nimittain (x)
    suattaapi_olla_etta (1)
      helvata (uuno_turhapuro)
    suattaapi_olla_etta (2)
      helvata (kauppaneuvos_tuura)
    vuan_suattaapi_olla
      voe_rahma
  eheheh
eheheh
```

Lisää löytyy kansiosta [esimerkit](esimerkit/):

| Ohjelma | Mitä se tekköö |
|---|---|
| [uunoturhapuro.cpp](esimerkit/uunoturhapuro.cpp) | FizzBuzz, vuan Uunolla ja Turhapurolla |
| [alkuluvut.cpp](esimerkit/alkuluvut.cpp) | Alkuluvut alle sadan |
| [fibonacci.cpp](esimerkit/fibonacci.cpp) | Fibonaccin luvut muistista, kunnes mittari pyörähtää ympäri |
| [kuulemma.cpp](esimerkit/kuulemma.cpp) | Kysyy nimen ja sanoo sen takaperin |
| [aivopieru.cpp](esimerkit/aivopieru.cpp) | Brainfuck-tulkki, eli todistus Turing-täydellisyydestä |

## Ajaminen

SpedeScript-ohjelman pääte on `.cpp`, koska vastuu on kääntäjällä. Ohjelman voi ajaa kahdella tavalla, ja molemmista pitää tulla sama tulos.

Kääntäjällä (C++11 tai uudempi), jolloin vastuu on kääntäjän:

```
c++ -std=c++11 -I. esimerkit/uunoturhapuro.cpp -o uuno && ./uuno
```

Tulkilla (Rust), jolloin vastuu on tulkin:

```
cargo run --release -- esimerkit/uunoturhapuro.cpp
```

Tulkki tarkistaa ohjelman ennen ajoa ja kertoo rivin, jolla on vikaa. Kääntäjä kertoo saman asian, mutta pitemmästi. Vivulla `--askelia N` tulkki lopettaa ohjelman, joka ei ota loppuakseen.

Testit ajavat jokaisen esimerkin sekä tulkilla että kääntäjällä ja vertaavat tulokset:

```
cargo test
```

## Kieli

Ohjelma alkaa rivillä `#include "spedescriptlib.hpp"`. Sen jälkeen esitellään muuttujat, ja lopuksi tulee pääohjelma `suottaapi olla` ... `eheheh`. Kommentti alkaa merkeillä `//`.

### Muuttujat

| Sana | Merkitys |
|---|---|
| `suottaapi nimi olla_vuan (2)` | Luku. Suottaapi olla kaks. 64 bittiä, ja pyörähtää ympäri kun tila loppuu. |
| `suattaapi nimi olla_vuan ("Uuno")` | Teksti. Suattaapi olla Uuno. |
| `nimi olla_vuan (arvo)` | Muuttujan uusi arvo. Sama sana kuin esittelyssä, ettei tarvitse muistella. |
| `muistaakseni (n)` | Muistipaikka numero `n`. Niitä on niin monta kuin tarvitaan, ja jokaisessa on muistaakseni nolla. |
| `muistaakseni (n) olla_vuan (arvo)` | Pannaan muistiin. |
| `kuulemma` | Rivi syötteestä. Jos ei kuulu enää mitään, se on tyhjä teksti. |

Kaikki muuttujat esitellään ennen pääohjelmaa. Tyyppi tarkistetaan: lukuun ei saa tekstiä eikä tekstiin lukua.

### Käskyt

| Sana | Merkitys |
|---|---|
| `nimittain (luku)` ... `eheheh` | Valinta. Ainoa ehtolause, muita ei tarvita. |
| `suattaapi_olla_etta (1)` | Haara, johon mennään jos luku on 1. Haarasta valutaan seuraavaan, ellei sanota mitään. |
| `vuan_suattaapi_olla` | Haara kaikelle muulle. |
| `aina_vuan (luku)` ... `eheheh` | Silmukka. Pyörii niin kauan kuin luku ei ole nolla. |
| `helvata (arvo)` | Tulostaa rivin **ja poistuu lohkosta**. Savolainen sanoo asiansa ja lähtee. |
| `tokasta (arvo)` | Tulostaa ilman rivinvaihtoa ja jää paikalle. |
| `antaa_olla` | Poistuu lohkosta sanomatta mitään. |
| `voe_rahma` | Tulostaa "Voe rähmä" ja lopettaa ohjelman koodilla 1. |
| `eheheh` | Lohko loppuu. |

`helvata` ja `antaa_olla` toimivat vain `nimittain`- tai `aina_vuan`-lohkon sisällä, ja ne poistuvat sisimmästä.

### Laskenta

Operaattoreita ei ole. Kaikki lasketaan sanomalla.

| Sana | Merkitys |
|---|---|
| `ynnee (a, b)` | Yhteenlasku. Jos jompikumpi on teksti, pannaan peräkkäin. Luvun saa tekstiksi sanomalla `ynnee ("", luku)`. |
| `vahentee (a, b)` | Vähennyslasku |
| `kertoo (a, b)` | Kertolasku |
| `jakkaa (a, b)` | Jakolasku, pyöristyy nollaa kohti |
| `jiannos (a, b)` | Jakojäännös |
| `sama_se (a, b)` | 1 jos samat, muuten 0. Käy luvuille ja teksteille. |
| `vahemman (a, b)` | 1 jos `a` on pienempi, muuten 0. Tekstit aakkosjärjestyksessä, tavallaan. |
| `ei_oo (a)` | 1 jos nolla, muuten 0 |
| `seka (a, b)` | 1 jos kumpikaan ei ole nolla |
| `tahi (a, b)` | 1 jos jompikumpi ei ole nolla |

### Tekstit

| Sana | Merkitys |
|---|---|
| `pituus (teksti)` | Merkkien määrä. Ääkköset lasketaan yhdeksi. |
| `pala (teksti, alku, maara)` | Pala tekstiä. Eka merkki on numero 0. |
| `koodi (teksti)` | Ekan merkin Unicode-numero, tyhjälle 0 |
| `merkki (luku)` | Merkki Unicode-numerosta |
| `luvuksi (teksti)` | Teksti luvuksi. Jos ei ole luku, niin se on nolla. |

### Voe rähmä

Kaikki ajonaikaiset vahingot ovat voe rähmiä. Nollalla jakaminen tulostaa "Voe rähmä" ja lopettaa ohjelman koodilla 1, ihan niin kuin `voe_rahma` itse.

### Kääntäjän vastuulla

- Jos samassa lausekkeessa on kaksi `kuulemma`a, kääntäjä päättää kumpi kuulee ensin. Tulkki kuuntelee vasemmalta oikealle.
- Kääntäjä hyväksyy kaikenlaista, mitä tulkki ei: operaattoreita, oktaalilukuja, muuttujia kesken ohjelman. Se ei ole enää SpedeScriptiä, ja vastuu on silloin kääntäjällä.
- Tulkki ei huoli muuttujan nimeksi kääntäjän omia sanoja, kuten `int` tai `main`.

## Turing-täydellisyys

Todistus on [esimerkit/aivopieru.cpp](esimerkit/aivopieru.cpp): Brainfuck-tulkki SpedeScriptillä. Muistipaikkoja on 2<sup>64</sup>, mikä ei pilkunviilaajan mielestä ole ääretön määrä. Teksteillä ei ole ylärajaa, joten pilkunviilaaja voi tallentaa nauhansa tekstiin.

## Lisenssi

[SpedeScript](https://janit.iki.fi/spedescript/) on vapaasti käytössä [savolaisen softalisenssin (SSL)](https://github.com/janit/spedescript/blob/master/LICENSE) määräämissä puitteissa.


<sup>*</sup> https://www.reddit.com/r/Suomi/comments/82d6rd/spedescript_ohjelmointikieli/dva1y60/
