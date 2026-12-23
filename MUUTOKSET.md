# Muutokset

## 2.0

SpedeScript on nyt Turing-täydellinen. Vanhat ohjelmat toimivat sellaisinaan.

### Uutta kielessä

- Silmukka `aina_vuan` ja sijoitus `nimi olla_vuan (arvo)`.
- Muisti: `muistaakseni (n)`, `menettaa_muistinsa` ja `muisti_palailee_patkittain`.
- Syöte: `kuulemma`.
- Tulostus ilman poistumista: `tokasta`. Poistuminen ilman tulostusta: `antaa_olla`.
- Onnellinen loppu: `hapy_endko`.
- Laskenta: `ynnee`, `vahentee`, `kertoo`, `jakkaa`, `jiannos`, `tupla_uuno`, `lottovoittaja` ja vakio `kymppitonni`.
- Vertailu ja logiikka: `sama_se`, `vahemman`, `ei_oo`, `seka`, `tahi`.
- Tekstit: `pituus`, `pala`, `koodi`, `merkki`, `luvuksi`.
- Kommentit merkeillä `//`.
- Nollalla jakaminen ja lotto ilman arpoja ovat voe rähmiä.

### Uutta ympärillä

- Tulkki `spede` Rustilla. Se tarkistaa ohjelman ennen ajoa ja kertoo virheen rivin.
- Selainversio WebAssemblynä, JavaScript-kääre ja kokeilusivu kansiossa `web/`.
- Kielen kuvaus tiedostossa `KIELI.md`.
- Esimerkkejä kansiossa `esimerkit/`, mukana Brainfuck-tulkki.
- Testit, jotka vertaavat tulkkia ja kääntäjää.

### Muuttunut

- `suottaapi` on 64-bittinen luku (ennen `int`), ja se pyörähtää ympäri kun tila loppuu.
- `spedescriptlib.hpp` tarvitsee C++11:n.
- `voe_rahma` lopettaa ohjelman mistä tahansa. Ennen se oli `return 1`.
- `suattaapi` ei ole enää paljas `std::string`, joten tekstiin ei voi vahingossa sijoittaa lukua.

## 1.0

Alkuperäinen SpedeScript vuodelta 2018: `suattaapi`, `suottaapi`, `olla`, `olla_vuan`, `nimittain`, `suattaapi_olla_etta`, `vuan_suattaapi_olla`, `helvata`, `eheheh` ja `voe_rahma`.
