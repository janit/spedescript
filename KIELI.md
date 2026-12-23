# SpedeScript 2.0: kielen kuvaus

Tämä on SpedeScriptin täydellinen kuvaus. Kielellä on kaksi toteutusta: `spedescriptlib.hpp`, jonka kanssa ohjelma on tavallista C++:aa, ja Rustilla tehty tulkki `spede`, joka pyörii myös selaimessa. Tässä kuvataan se kieli, jonka tulkki hyväksyy. Jokaisen tässä kuvatun ohjelman pitää antaa sama tulos molemmilla.

Jos kuvaus ja kääntäjä ovat eri mieltä, vastuu on kääntäjällä.

## 1. Ohjelman rakenne

```
#include "spedescriptlib.hpp"

suottaapi laskuri olla_vuan (3)
suattaapi sanoma olla_vuan ("eheheh")

suottaapi olla
  aina_vuan (laskuri)
    tokasta (ynnee (sanoma, "\n"))
    laskuri olla_vuan (vahentee (laskuri, 1))
  eheheh
eheheh
```

Ohjelmassa on kolme osaa tässä järjestyksessä:

1. Rivi `#include "spedescriptlib.hpp"`. Sen pitää olla ohjelman ensimmäinen asia (kommentteja ja tyhjiä rivejä saa olla edellä), ja se sanotaan tasan kerran. Muita `#`-rivejä ei ole.
2. Muuttujien esittelyt, nolla tai useampi.
3. Pääohjelma `suottaapi olla` ... `eheheh`. Sen jälkeen ei tule enää mitään.

Rivinvaihdoilla ja sisennyksillä ei ole merkitystä, paitsi että `#include` on omalla rivillään, kommentti loppuu rivin loppuun ja merkkijono ei jatku seuraavalle riville.

### Kielioppi

```
ohjelma     = include { esittely } "suottaapi" "olla" { lause } "eheheh"
esittely    = ( "suottaapi" | "suattaapi" ) nimi "olla_vuan" "(" lauseke ")"

lause       = "helvata" "(" lauseke ")"
            | "tokasta" "(" lauseke ")"
            | "antaa_olla"
            | "voe_rahma"
            | "hapy_endko"
            | "menettaa_muistinsa"
            | "muisti_palailee_patkittain"
            | nimi "olla_vuan" "(" lauseke ")"
            | "muistaakseni" "(" lauseke ")" "olla_vuan" "(" lauseke ")"
            | "nimittain" "(" lauseke ")" { haara } "eheheh"
            | "aina_vuan" "(" lauseke ")" { lause } "eheheh"
haara       = ( "suattaapi_olla_etta" "(" luku ")" | "vuan_suattaapi_olla" ) { lause }

lauseke     = luku | merkkijono | nimi | "kuulemma" | "kymppitonni"
            | "muistaakseni" "(" lauseke ")"
            | funktio "(" lauseke { "," lauseke } ")"
```

## 2. Sanasto

### Kommentit ja tyhjä

`//` aloittaa kommentin, joka jatkuu rivin loppuun. Välilyönti, sarkain ja rivinvaihto erottavat sanoja.

### Luvut

Kokonaisluku kymmenjärjestelmässä, edessä saa olla `-` kiinni numerossa: `0`, `42`, `-7`.

- Etunollia ei saa olla (`010`), koska kääntäjä lukisi ne oktaalina.
- Luvun pitää olla välillä −9223372036854775807 … 9223372036854775807.
- Desimaalilukuja ei ole.

### Merkkijonot

Lainausmerkkien välissä, yhdellä rivillä. Ääkköset ja muut Unicode-merkit käyvät sellaisenaan.

| Merkintä | Merkitys |
|---|---|
| `\n` | rivinvaihto |
| `\t` | sarkain |
| `\"` | lainausmerkki |
| `\\` | kenoviiva |

Muita `\`-merkintöjä ei ole. Kahta kysymysmerkkiä peräkkäin (`??`) ei saa olla merkkijonossa, koska vanha kääntäjä voi tulkita ne omalla tavallaan.

### Nimet

Muuttujan nimessä on kirjaimia `a`–`z` ja `A`–`Z`, numeroita ja alaviivoja, eikä se ala numerolla. Ääkkösiä nimessä ei saa olla. Nimeksi ei kelpaa:

- SpedeScriptin oma sana (luku 9),
- C++:n varattu sana tai `main`, `std`, `spede`, `NULL`, `EOF`, `stdin`, `stdout`, `stderr`, `errno`,
- nimi, joka alkaa alaviivalla tai sanalla `spede_`, tai jossa on kaksi alaviivaa peräkkäin.

## 3. Tyypit ja muuttujat

Tyyppejä on kaksi.

| Tyyppi | Sana | Sisältö |
|---|---|---|
| luku | `suottaapi` | 64-bittinen etumerkillinen kokonaisluku |
| teksti | `suattaapi` | jono Unicode-merkkejä, pituutta ei ole rajattu |

```
suottaapi ika olla_vuan (42)
suattaapi nimi olla_vuan ("Uuno")
```

- Kaikki muuttujat esitellään ennen pääohjelmaa. Pääohjelman sisällä ei voi esitellä muuttujia.
- Jokaisella muuttujalla on alkuarvo. Alkuarvo voi olla mikä tahansa lauseke, myös `kuulemma`, ja se saa käyttää aiemmin esiteltyjä muuttujia.
- Alkuarvot lasketaan esittelyjärjestyksessä ennen pääohjelmaa.
- Samaa nimeä ei voi esitellä kahdesti.
- Tyyppi tarkistetaan ennen ajoa. Lukuun ei voi panna tekstiä eikä tekstiin lukua. Muunnokset tehdään sanoilla `ynnee ("", luku)` ja `luvuksi (teksti)`.

Totuusarvoja ei ole. Ehto on luku: nolla on epätosi, kaikki muu on totta. Vertailut palauttavat 1 tai 0.

### Muisti

`muistaakseni (n)` on muistipaikka numero `n`. Numero voi olla mikä tahansa luku, myös negatiivinen. Paikkoja ei esitellä: jokaisessa on nolla, kunnes sinne pannaan jotain. Muistipaikassa on aina luku.

```
muistaakseni (5) olla_vuan (99)
tokasta (muistaakseni (5))
```

Muistin voi myös menettää, ks. `menettaa_muistinsa` luvussa 4.

## 4. Lauseet

### `nimi olla_vuan (lauseke)`

Antaa muuttujalle uuden arvon. Tyypin pitää täsmätä.

### `muistaakseni (paikka) olla_vuan (lauseke)`

Panee luvun muistipaikkaan. Molemmat lausekkeet ovat lukuja.

### `tokasta (lauseke)`

Tulostaa arvon ilman rivinvaihtoa. Luku tulostuu kymmenjärjestelmässä, teksti sellaisenaan.

### `helvata (lauseke)`

Tulostaa arvon ja rivinvaihdon **ja poistuu sisimmästä `nimittain`- tai `aina_vuan`-lohkosta**. Sama kuin `tokasta`, rivinvaihto ja `antaa_olla`. Ei kelpaa lohkojen ulkopuolella.

### `antaa_olla`

Poistuu sisimmästä `nimittain`- tai `aina_vuan`-lohkosta. Ei kelpaa lohkojen ulkopuolella.

### `voe_rahma`

Tulostaa `Voe rähmä` ja rivinvaihdon ja lopettaa koko ohjelman koodilla 1.

### `hapy_endko`

Lopettaa koko ohjelman koodilla 0 tulostamatta mitään. Onnellinen loppu kesken kaiken.

### `menettaa_muistinsa`

Tyhjentää kaikki muistipaikat. Jokaisessa on sen jälkeen taas nolla. Muuttujiin tämä ei vaikuta, vain siihen mitä on pantu muistiin sanalla `muistaakseni`.

Menetetty muisti ei katoa heti lopullisesti, vaan jää odottamaan palailua. Jos muisti menetetään uudestaan ennen kuin se on palaillut, edellinen menetys on lopullinen.

### `muisti_palailee_patkittain`

Palauttaa menetetyn muistin, mutta vain niihin paikkoihin, joissa on nyt nolla. Jos paikkaan on menetyksen jälkeen ehditty panna jotain muuta, se jää voimaan. Palailun jälkeen ei ole enää mitään palailtavaa, joten toinen `muisti_palailee_patkittain` peräkkäin ei tee mitään.

```
muistaakseni (1) olla_vuan (7)
muistaakseni (2) olla_vuan (8)
menettaa_muistinsa
muistaakseni (2) olla_vuan (99)
muisti_palailee_patkittain
```

Tämän jälkeen paikassa 1 on 7 ja paikassa 2 on 99.

### `nimittain (luku)` ... `eheheh`

Valinta. Lohkossa on haaroja, ja jokainen haara alkaa joko sanoilla `suattaapi_olla_etta (luku)` tai sanalla `vuan_suattaapi_olla`.

1. Lauseke lasketaan kerran.
2. Jos jonkin `suattaapi_olla_etta`-haaran luku on sama, suoritus alkaa siitä haarasta.
3. Muuten suoritus alkaa `vuan_suattaapi_olla`-haarasta, jos sellainen on. Sen ei tarvitse olla viimeisenä.
4. Muuten lohko ohitetaan.
5. Haaran lopusta **valutaan seuraavaan haaraan**, kunnes vastaan tulee `helvata`, `antaa_olla`, `voe_rahma`, `hapy_endko` tai lohkon loppu.

Säännöt:

- `suattaapi_olla_etta` tarvitsee kirjoitetun luvun, ei lauseketta eikä muuttujaa.
- Sama luku voi olla vain yhdessä haarassa, ja `vuan_suattaapi_olla` vain kerran.
- Lohko alkaa haaralla. Lauseita ei voi olla ennen ensimmäistä haaraa.
- Haara voi olla tyhjä, ja koko lohko voi olla tyhjä.

Muuta ehtolausetta ei ole. Ehto "jos a on pienempi kuin b" kirjoitetaan näin:

```
nimittain (vahemman (a, b))
  suattaapi_olla_etta (1)
    tokasta ("pienempi")
    antaa_olla
  vuan_suattaapi_olla
    tokasta ("ei pienempi")
eheheh
```

### `aina_vuan (luku)` ... `eheheh`

Silmukka. Lauseke lasketaan ennen jokaista kierrosta, ja kierros ajetaan, jos tulos ei ole nolla. Silmukasta pääsee pois myös sanoilla `helvata` ja `antaa_olla`.

Koska `helvata` poistuu sisimmästä lohkosta, silmukan sisällä olevan `nimittain`-lohkon `helvata` poistuu vain valinnasta, ei silmukasta. Tulostamiseen silmukassa käytetään sanaa `tokasta`.

## 5. Lausekkeet

Lauseke on luku, merkkijono, muuttuja, `muistaakseni (n)`, `kuulemma`, `kymppitonni` tai funktion kutsu. Operaattoreita (`+`, `<`, `==`) ei ole.

Funktion parametrit lasketaan tulkissa vasemmalta oikealle. Molemmat lasketaan aina, myös sanoissa `seka` ja `tahi`.

### `kuulemma`

Lukee yhden rivin syötteestä ja palauttaa sen tekstinä ilman rivinvaihtoa. Kun syöte on loppu, palauttaa tyhjän tekstin. Tyhjää riviä ja syötteen loppua ei voi erottaa toisistaan.

### `kymppitonni`

Luku 10000. Sitä ei voi muuttaa.

### Laskenta

| Funktio | Parametrit | Tulos | Merkitys |
|---|---|---|---|
| `ynnee (a, b)` | luku, luku | luku | `a + b` |
| `ynnee (a, b)` | toinen tai molemmat tekstejä | teksti | pannaan peräkkäin, luku ensin tekstiksi |
| `vahentee (a, b)` | luku, luku | luku | `a − b` |
| `kertoo (a, b)` | luku, luku | luku | `a × b` |
| `jakkaa (a, b)` | luku, luku | luku | `a / b`, pyöristys nollaa kohti: `jakkaa (-7, 2)` on −3 |
| `jiannos (a, b)` | luku, luku | luku | jakojäännös, etumerkki `a`:n mukaan: `jiannos (-7, 2)` on −1 |
| `tupla_uuno (a)` | luku | luku | `a × 2` |
| `tupla_uuno (a)` | teksti | teksti | sama teksti kahdesti peräkkäin |
| `lottovoittaja (n)` | luku | luku | arvottu luku väliltä 0 … `n` − 1 |

Kun tulos ei mahdu 64 bittiin, se pyörähtää ympäri: `ynnee (9223372036854775807, 1)` on −9223372036854775808. Nollalla jakaminen on voe rähmä (luku 6).

`lottovoittaja` arpoo joka ajolla eri luvut, eivätkä kääntäjä ja tulkki arvo samoja. Jos `n` on nolla tai negatiivinen, arpoja ei ole ja tulos on voe rähmä. Lukua väliltä 1 … 39 varten sanotaan `ynnee (lottovoittaja (39), 1)`.

### Vertailu ja logiikka

| Funktio | Parametrit | Tulos |
|---|---|---|
| `sama_se (a, b)` | kaksi lukua tai kaksi tekstiä | 1 jos samat, muuten 0 |
| `vahemman (a, b)` | kaksi lukua tai kaksi tekstiä | 1 jos `a` on pienempi, muuten 0 |
| `ei_oo (a)` | luku | 1 jos `a` on nolla, muuten 0 |
| `seka (a, b)` | luku, luku | 1 jos kumpikaan ei ole nolla, muuten 0 |
| `tahi (a, b)` | luku, luku | 1 jos jompikumpi ei ole nolla, muuten 0 |

Tekstejä verrataan merkki kerrallaan Unicode-numeron mukaan, joten `ä` tulee `z`:n jälkeen. Lukua ja tekstiä ei voi verrata keskenään.

Muut vertailut saa näistä: "suurempi" on `vahemman (b, a)` ja "eri" on `ei_oo (sama_se (a, b))`.

### Tekstit

| Funktio | Parametrit | Tulos | Merkitys |
|---|---|---|---|
| `pituus (t)` | teksti | luku | merkkien määrä |
| `pala (t, alku, maara)` | teksti, luku, luku | teksti | `maara` merkkiä kohdasta `alku` alkaen |
| `koodi (t)` | teksti | luku | ensimmäisen merkin Unicode-numero, tyhjälle 0 |
| `merkki (n)` | luku | teksti | merkki, jonka Unicode-numero on `n` |
| `luvuksi (t)` | teksti | luku | tekstin luku |

- Merkit lasketaan Unicode-merkkeinä, ei tavuina: `pituus ("rähmä")` on 5.
- `pala`: ensimmäinen merkki on kohdassa 0. Negatiivinen `alku` on 0. Jos `maara` on nolla tai negatiivinen, tulos on tyhjä. Jos teksti loppuu kesken, saa sen mitä on.
- `merkki`: jos `n` ei ole kelvollinen Unicode-numero (negatiivinen, yli 1114111 tai väliltä 55296–57343), tulos on tyhjä teksti.
- `luvuksi`: välilyönnit, sarkaimet ja rivinvaihdot alusta ja lopusta ohitetaan. Jäljelle pitää jäädä numeroita, joiden edessä saa olla `-`. Etunollat käyvät (`"007"` on 7), plusmerkki ei. Jos teksti ei ole tällainen tai luku ei mahdu, tulos on 0.

## 6. Voe rähmä ja lopetuskoodit

| Tapaus | Tuloste | Koodi |
|---|---|---|
| Ohjelma pääsee loppuun | | 0 |
| `voe_rahma` | `Voe rähmä` | 1 |
| `hapy_endko` | | 0 |
| Jako tai jakojäännös nollalla | `Voe rähmä` | 1 |
| `lottovoittaja (n)`, kun `n` on alle 1 | `Voe rähmä` | 1 |
| Ohjelmassa on virhe (vain tulkki) | virhe ja rivinumero virhevirtaan | 2 |
| Askeleet loppuivat (vain tulkki, `--askelia`) | virhe virhevirtaan | 3 |

Voe rähmää ennen tulostettu teksti jää näkyviin. Kääntäjällä käännetyssä ohjelmassa virheet tulevat kääntäjältä, käännösaikana.

Ohjelma, joka ei ota loppuakseen, pyörii kunnes joku sammuttaa sen.

## 7. Toteutukset

### Kääntäjä

```
c++ -std=c++11 -I. ohjelma.cpp -o ohjelma
./ohjelma < syote.txt
```

`spedescriptlib.hpp` tarvitsee C++11:n tai uudemman.

### Tulkki

```
cargo build --release
target/release/spede ohjelma.cpp < syote.txt
target/release/spede --askelia 1000000 ohjelma.cpp
```

Tulkki tarkistaa koko ohjelman ennen kuin ajaa riviäkään. Virheilmoitus on muotoa `ohjelma.cpp: rivi 3: ...`. Askel on yksi suoritettu lause tai yksi silmukan kierros.

Rust-kirjastona:

```rust
let ohjelma = spedescript::parse(lahdekoodi)?;
let koodi = spedescript::run(&ohjelma, &mut syote, &mut tuloste, Some(1_000_000))?;
```

`parse` palauttaa syntaksipuun tai virheen (`line`, `message`). `run` lukee syötteen `BufRead`ista, kirjoittaa `Write`en ja palauttaa lopetuskoodin 0 tai 1. `run_source` tekee molemmat ja palauttaa tulosteen tekstinä. `run_seeded` on sama kuin `run`, mutta `lottovoittaja`n siemenluku annetaan itse.

### Selain

`web/` sisältää tulkin WebAssemblynä (`spedescript.wasm`, noin 90 kt), JavaScript-kääreen ja kokeilusivun.

```js
import { lataaSpede } from "./spedescript.js";

const spede = await lataaSpede();
const vastaus = spede.aja(ohjelma, { syote: "Härski Hartikainen\n", askelia: 1_000_000, arvonta: 0.42 });
```

`aja` palauttaa jommankumman:

| Tapaus | Vastaus |
|---|---|
| Ohjelma ajettiin | `{ ok: true, tulos: "...", koodi: 0 }` (koodi on 0 tai 1) |
| Ohjelmassa on virhe | `{ ok: false, rivi: 3, viesti: "...", tulos: "" }` |
| Askeleet loppuivat | `{ ok: false, rivi: 0, viesti: "...", tulos: "siihen asti tulostettu" }` |

- `syote` on koko syöte kerralla. `kuulemma` lukee siitä rivin kerrallaan.
- `askelia` on oletuksena 50 miljoonaa, ettei selain jää jumiin. Nolla poistaa rajan.
- `arvonta` on `lottovoittaja`n siemenluku. Oletuksena se on `Math.random()`. Samalla siemenellä tulee sama arvonta.
- `lataaSpede(lahde)` ottaa osoitteen tai valmiiksi luetut tavut. Ilman parametria se hakee `spedescript.wasm`in omasta kansiostaan.
- Sivu pitää avata palvelimen kautta (`python3 -m http.server` repon juuressa ja selaimella `http://localhost:8000/web/`), koska selain ei lataa WebAssemblyä suoraan levyltä.

`web/build.sh` kääntää wasmin uudestaan ja `node web/testaa.mjs` ajaa esimerkit sen läpi.

## 8. Missä kääntäjä ja tulkki eroavat

Tulkki on tiukempi. Kääntäjä hyväksyy kaiken, mikä on C++:aa, tulkki vain sen, mikä on SpedeScriptiä.

| Asia | Tulkki | Kääntäjä |
|---|---|---|
| Kaksi `kuulemma`a samassa lausekkeessa | vasen kuulee ensin | kääntäjä päättää |
| Operaattorit, `if`, `for`, omat funktiot | virhe | kelpaa |
| Etunollat (`010`) | virhe | oktaaliluku 8 |
| Muuttujan esittely pääohjelmassa | virhe | kelpaa, joskus |
| Lause ennen `nimittain`-lohkon ensimmäistä haaraa | virhe | kelpaa, mutta sitä ei ajeta |
| `suattaapi_olla_etta` lausekkeella | virhe | kelpaa, jos lauseke on vakio |
| Syötteessä rikkinäistä UTF-8:aa | korvataan merkillä � | menee läpi sellaisenaan |
| Askelraja | on | ei ole |
| `lottovoittaja`n arvonta | oma kone, siemenen voi antaa | kääntäjän kone |

Molemmat laskevat samalla tavalla: 64 bittiä, ympäripyörähdys, jako nollaa kohti ja voe rähmä nollalla jaettaessa.

## 9. Kaikki sanat

Nämä ovat varattuja, eikä niitä voi käyttää muuttujan nimenä.

| Sana | Laji | Luku |
|---|---|---|
| `suottaapi` | tyyppi: luku | 3 |
| `suattaapi` | tyyppi: teksti | 3 |
| `olla` | pääohjelman alku | 1 |
| `olla_vuan` | alkuarvo ja sijoitus | 3, 4 |
| `nimittain` | valinta | 4 |
| `suattaapi_olla_etta` | valinnan haara | 4 |
| `vuan_suattaapi_olla` | valinnan oletushaara | 4 |
| `aina_vuan` | silmukka | 4 |
| `eheheh` | lohkon loppu | 4 |
| `helvata` | tulosta rivi ja poistu lohkosta | 4 |
| `tokasta` | tulosta | 4 |
| `antaa_olla` | poistu lohkosta | 4 |
| `voe_rahma` | lopeta koodilla 1 | 4, 6 |
| `hapy_endko` | lopeta koodilla 0 | 4, 6 |
| `muistaakseni` | muistipaikka | 3 |
| `menettaa_muistinsa` | tyhjennä muisti | 4 |
| `muisti_palailee_patkittain` | palauta menetetty muisti | 4 |
| `kuulemma` | rivi syötteestä | 5 |
| `kymppitonni` | luku 10000 | 5 |
| `ynnee`, `vahentee`, `kertoo`, `jakkaa`, `jiannos`, `tupla_uuno`, `lottovoittaja` | laskenta | 5 |
| `sama_se`, `vahemman`, `ei_oo`, `seka`, `tahi` | vertailu ja logiikka | 5 |
| `pituus`, `pala`, `koodi`, `merkki`, `luvuksi` | tekstit | 5 |

## 10. Mistä sanat tulevat

Kieli on nimetty [Pertti "Spede" Pasasen](https://fi.wikipedia.org/wiki/Spede_Pasanen) (1930–2001) mukaan. Spede syntyi Kuopiossa, ja siksi kieli puhuu savoa: savolainen ei sano että asia on jotenkin, vaan että se suattaapi olla. Vastuu siirtyy kuulijalle, ja SpedeScriptissä kääntäjälle.

Spede kirjoitti ja tuotti [Uuno Turhapuro](https://fi.wikipedia.org/wiki/Uuno_Turhapuro) -elokuvat (1973–2004), joissa Vesa-Matti Loiri esitti Uunoa ja Spede itse Härski Hartikaista. Osa sanoista on suoraan elokuvien nimistä.

| Sana | Mistä |
|---|---|
| `suattaapi`, `suottaapi`, `olla_vuan`, `vuan_suattaapi_olla` | Savon murre. Suattaapi olla, vuan suattaapi olla olemattakii. |
| `eheheh` | Naurahdus, jolla asia on loppuun käsitelty. |
| `voe_rahma` | Savolainen toteamus siitä, että jokin meni pieleen. |
| `kuulemma` | Tieto on toisen käden tietoa, eikä ohjelma vastaa sen oikeellisuudesta. |
| `muistaakseni` | Muisti on olemassa, mutta siitä ei mennä takuuseen. |
| `lottovoittaja` | *Lottovoittaja UKK Turhapuro* (1976) |
| `hapy_endko` | *Häpy Endkö? Eli kuinka Uuno Turhapuro sai niin kauniin ja rikkaan vaimon* (1977) |
| `menettaa_muistinsa` | *Uuno Turhapuro menettää muistinsa* (1982) |
| `muisti_palailee_patkittain` | *Uuno Turhapuron muisti palailee pätkittäin* (1983) |
| `tupla_uuno` | *Tupla-Uuno* (1988) |
| `kymppitonni` | Speden luoma tietovisa *Kymppitonni* (1985–), jonka pääpalkinto oli 10 000 markkaa |

Esimerkeissä esiintyvät Uuno Turhapuro, hänen appiukkonsa vuorineuvos Tuura sekä korjaamon miehet Härski Hartikainen ja Sörsselssön (Simo Salminen).

## 11. Turing-täydellisyys

Kielessä on silmukka, valinta, sijoitus ja muisti, jonka kokoa ei ole rajattu ohjelmassa. [esimerkit/aivopieru.cpp](esimerkit/aivopieru.cpp) on Brainfuck-tulkki SpedeScriptillä, ja Brainfuck on Turing-täydellinen.

Muistipaikan numero on 64-bittinen, joten paikkoja on 2<sup>64</sup>. Teksteillä ei ole ylärajaa, joten aidosti rajaton muisti saadaan tallentamalla nauha tekstiin. Käytännössä kone loppuu ennen kumpaakaan.
