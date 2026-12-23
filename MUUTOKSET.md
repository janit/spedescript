# Muutokset

Versiot on merkitty gitiin tageilla `v1.0` ja `v2.0`.

## 2.0:n jälkeen

Kieli ei ole muuttunut. Näitä ei ole vielä merkitty versioksi.

- **Kotisivu** [spedescript.256.fi](https://spedescript.256.fi/) kansiossa `kotisivu/`. Sivut, kielen kuvaus ja tulkki ovat yksi WebAssembly-tiedosto, ja jokaisen kokonaisen esimerkin voi ajaa ja muuttaa selaimessa. Sivua tarjoilee oma riippuvuudeton palvelin Firecracker-mikrovirtuaalikoneessa.
- **Vikkelyyskoe**, reaktiopeli osoitteessa [spedescript.256.fi/vikkelyyskoe/](https://spedescript.256.fi/vikkelyyskoe/). Säännöt ovat SpedeScript-ohjelma [esimerkit/vikkelyyskoe.cpp](esimerkit/vikkelyyskoe.cpp), joka ajetaan kerran jokaista valoa ja napinpainallusta kohti. Selain pitää aikaa ja sytyttää lamput.
- Kirjaston `json_string` on nyt julkinen, koska kotisivu tarvitsee sitä.

## 2.0 (23.12.2026)

SpedeScript on nyt Turing-täydellinen, sillä on kaksi toteutusta ja se toimii selaimessa. Kaikki 1.0:n ohjelmat toimivat sellaisinaan.

### Uutta kielessä

Rakenteet:

- `aina_vuan (luku)` ... `eheheh`: silmukka, joka pyörii niin kauan kuin luku ei ole nolla.
- `nimi olla_vuan (arvo)`: muuttujan arvon voi vaihtaa pääohjelmassa. Sama sana kuin esittelyssä.
- `tokasta (arvo)`: tulostaa ilman rivinvaihtoa eikä poistu lohkosta.
- `antaa_olla`: poistuu lohkosta tulostamatta mitään.
- `hapy_endko`: lopettaa ohjelman koodilla 0.
- `//` aloittaa kommentin.

Muisti ja syöte:

- `muistaakseni (n)`: numeroitu muistipaikka, jota voi lukea ja johon voi sijoittaa. Paikkoja ei esitellä, ja jokaisessa on aluksi nolla.
- `menettaa_muistinsa`: tyhjentää kaikki muistipaikat.
- `muisti_palailee_patkittain`: palauttaa menetetyn muistin niihin paikkoihin, joissa on nolla.
- `kuulemma`: lukee rivin syötteestä.

Laskenta (operaattoreita ei edelleenkään ole):

- `ynnee`, `vahentee`, `kertoo`, `jakkaa`, `jiannos`.
- `tupla_uuno`: luku kahdella kerrottuna tai teksti kahteen kertaan.
- `lottovoittaja (n)`: arvottu luku väliltä 0 … n − 1.
- `kymppitonni`: vakio 10000.
- `sama_se`, `vahemman`, `ei_oo`, `seka`, `tahi`: vertailu ja logiikka. Tulos on 1 tai 0.

Tekstit:

- `ynnee` panee tekstit peräkkäin ja muuttaa luvun tekstiksi.
- `pituus`, `pala`, `koodi`, `merkki`, `luvuksi`. Merkit lasketaan Unicode-merkkeinä, joten ääkköset ovat yhden mittaisia.

Voe rähmät:

- Nollalla jakaminen ja `lottovoittaja` ilman arpoja tulostavat "Voe rähmä" ja lopettavat ohjelman koodilla 1.

### Uutta ympärillä

- **Tulkki `spede`** (Rust, ei riippuvuuksia). Tarkistaa tyypit ja rakenteen ennen ajoa ja kertoo virheen rivinumeron. `--askelia N` katkaisee ohjelman, joka ei ota loppuakseen.
- **Selainversio** kansiossa `web/`: tulkki WebAssemblynä (noin 90 kt), JavaScript-kääre `spedescript.js` ja kokeilusivu `index.html`.
- **Kielen kuvaus** [KIELI.md](KIELI.md): kielioppi, jokainen sana reunatapauksineen, lopetuskoodit, Rust- ja JavaScript-rajapinnat sekä kääntäjän ja tulkin erot.
- **Esimerkit** kansiossa `esimerkit/`: FizzBuzz Uunolla ja Turhapurolla, alkuluvut, Fibonacci, nimen kääntäjä, muistinmenetys, Kymppitonni, lotto ja Brainfuck-tulkki, joka toimii todistuksena Turing-täydellisyydestä.
- **Testit**: `cargo test` ajaa jokaisen esimerkin ja reunatapauksen sekä tulkilla että C++-kääntäjällä ja vertaa tulokset. `node web/testaa.mjs` ajaa samat ohjelmat selainversiolla.

### Muuttunut

Nämä voivat näkyä, jos on kirjoittanut 1.0:lla jotain muuta kuin `test.cpp`:n:

- `suottaapi` on 64-bittinen luku (ennen `int`). Kun tila loppuu, luku pyörähtää ympäri.
- `suattaapi` on oma tekstityyppinsä (ennen paljas `std::string`). Tekstiin ei voi enää vahingossa sijoittaa lukua, eikä C++:n merkkijonometodeja voi kutsua suoraan.
- `voe_rahma` lopettaa ohjelman mistä tahansa (ennen `return 1`, joka toimi vain pääohjelmassa).
- `helvata` tulostaa rivinvaihdon mutta ei enää tyhjennä tulostuspuskuria joka kerta. Tuloste on sama, ja se tulee perille viimeistään kun ohjelma loppuu tai kysyy jotain.
- `spedescriptlib.hpp` tarvitsee C++11:n tai uudemman.
- Pääohjelma `suottaapi olla` on kääntäjän silmissä oma funktionsa, jota `main` kutsuu.
- Uudet sanat ovat varattuja. Jos vanhassa ohjelmassa on muuttuja nimeltä `pituus`, `pala`, `koodi`, `merkki`, `seka` tai jokin muu uusista sanoista, se pitää nimetä uudestaan.

### Korjattu

- README: "teenpäin" on nyt "eteenpäin", ja lauseesta "käyttää aikaa ja niiden muisteluun" lähti ylimääräinen "ja".
- README: Q#-linkki osoittaa Microsoftin nykyiseen osoitteeseen.
- README kertoo nyt, miten ohjelma käännetään ja ajetaan.

## 1.0 (6.3.2018)

Ensimmäinen SpedeScript. Koko versio syntyi yhden päivän aikana.

### Kieli

- Aluksi kieli oli pelkkä luonnos README:ssä: `nimittäin`, `suottaapi olla että x=1`, `vuan suottaapi olla`, `voe rähmä` ja `eh-eh-eh`. Sitä ei voinut ajaa millään.
- Niko Järvinen teki kielestä ajettavan ([pull request #1](https://github.com/janit/spedescript/pull/1)): `spedescriptlib.hpp` määrittelee sanat C++:n makroina, joten SpedeScript-ohjelma on C++-ohjelma. Perusteluna oli, että C++ on nopeampi kuin Java, jolla ArnoldC toimii.
- Sanat: `suattaapi` (teksti), `suottaapi` (luku), `olla` (pääohjelma), `olla_vuan` (alkuarvo), `nimittain` (valinta), `suattaapi_olla_etta` (haara), `vuan_suattaapi_olla` (oletushaara), `helvata` (tulosta ja poistu), `eheheh` (lohkon loppu) ja `voe_rahma` (tulosta "Voe rähmä" ja palauta 1).
- `test.cpp`: esimerkkiohjelma, joka tulostaa "Tuura".

### Rajat

- Ei silmukoita, sijoitusta, laskentaa eikä syötettä. Kielellä pystyi valitsemaan yhden valmiiksi kirjoitetuista arvoista ja tulostamaan sen.
- `suottaapi` oli `int` ja `suattaapi` oli `std::string`.

### Lisenssi ja lupaukset

- Savolainen softalisenssi (SSL). Ensimmäisessä versiossa vastuu siirtyi koodarille, lopullisessa ohjelmointikielen kääntäjälle.
- README:n lupaus: ensimmäinen ohjelmointikieli, jossa koodin oikeellisuus ei ole ohjelmoijan vaan kääntäjän vastuulla.
- Soveltuvuus savolaisen koulukunnan kvanttitietokoneille sekä tekoäly- ja lohkoketjutoteutuksiin, ja vertailu Microsoftin Q#-kieleen.
