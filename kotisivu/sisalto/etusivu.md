## Mikä tämä on

SpedeScript on jo edesmenneen suurmiehen, [Pertti Olavi "Spede" Pasasen](https://fi.wikipedia.org/wiki/Spede_Pasanen), ja alitajuisesti [ArnoldC](http://lhartikk.github.io/ArnoldC/):n innoittama mullistava ohjelmointikieli. Se puhuu savoa, koska Spede syntyi Kuopiossa.

Kielen ydinajatus on, että se on helppo oppia, koska niin paljon hoituu samoilla sanoilla. Ei tarvitse käyttää aikaa niiden muisteluun. `olla_vuan` antaa muuttujalle alkuarvon ja myöhemmin uuden arvon. `nimittain` on ainoa ehtolause. Operaattoreita ei ole lainkaan.

SpedeScript sopii erinomaisesti savolaisen koulukunnan mukaisen arkkitehtuurin omaavien kvanttitietokoneiden ohjelmointiin. Tekoäly- ja lohkoketjutoteutuksiin se on omiaan, ja se on aito vaihtoehto [Microsoftin Q#-kielelle](https://learn.microsoft.com/en-us/azure/quantum/qsharp-overview).

## Mitä sillä voi tehdä

Versiosta 2.0 alkaen SpedeScript on Turing-täydellinen, eli sillä voi tehdä kaiken minkä muillakin kielillä, kunhan jaksaa.

| Tarve | Sana |
|---|---|
| Valinta | `nimittain`, `suattaapi_olla_etta`, `vuan_suattaapi_olla` |
| Silmukka | `aina_vuan` |
| Tulostus | `helvata` (sanoo ja lähtee), `tokasta` (sanoo ja jää) |
| Muisti | `muistaakseni`, `menettaa_muistinsa`, `muisti_palailee_patkittain` |
| Syöte | `kuulemma` |
| Laskenta | `ynnee`, `vahentee`, `kertoo`, `jakkaa`, `jiannos`, `tupla_uuno` |
| Arvonta | `lottovoittaja` |
| Virheenkäsittely | `voe_rahma` |
| Onnellinen loppu | `hapy_endko` |

Jokainen sana on selitetty [kielen kuvauksessa](#/kieli), ja valmiita ohjelmia on [esimerkeissä](#/esimerkit).

## Kolme tapaa ajaa

SpedeScript-ohjelman pääte on `.cpp`, koska jokainen SpedeScript-ohjelma on myös C++-ohjelma.

- **Kääntäjällä.** Vastuu on kääntäjän.
- **Tulkilla.** Vastuu on tulkin.
- **Selaimessa.** Vastuu on selaimen. Tämä sivu tekee juuri niin: jokaisen ohjelman, jonka vieressä on Aja-nappi, voi muokata ja ajaa tässä.

Kaikista kolmesta tulee sama tulos. Ohjeet ovat sivulla [Aloita](#/aloita).

## Lisenssi

SpedeScript on vapaasti käytössä [savolaisen softalisenssin (SSL)](https://github.com/janit/spedescript/blob/master/LICENSE) määräämissä puitteissa:

> Kun SpedeScriptillä koodaa niin vastuu siirtyy ohjelmointikielen kääntäjälle.
