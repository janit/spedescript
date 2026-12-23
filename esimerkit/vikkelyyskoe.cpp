#include "spedescriptlib.hpp"

// Vikkelyyskoe. Valot syttyvät yksi kerrallaan ja koko ajan vikkelämmin,
// ja napit painetaan samassa järjestyksessä kuin valot syttyivät.
//
// SpedeScriptissä ei ole kelloa, joten ohjelma ajetaan kerran jokaista
// tapahtumaa kohti. Pelin tila kuullaan syötteestä ja kerrotaan takaisin
// tulosteessa. Kello ja lamput ovat kuulijan vastuulla.
//
// Tapahtuma: 0 = peli alkaa, 1-4 = pelaaja painoi nappia, 5 = uusi valo.

suottaapi tapahtuma olla_vuan (luvuksi (kuulemma))
suattaapi jono olla_vuan (kuulemma)
suottaapi pisteet olla_vuan (luvuksi (kuulemma))
suottaapi viive olla_vuan (luvuksi (kuulemma))
suottaapi edellinen olla_vuan (luvuksi (kuulemma))

suottaapi valo olla_vuan (0)
suottaapi ohi olla_vuan (0)
suattaapi syy olla_vuan ("")

suottaapi olla
  nimittain (tapahtuma)
    suattaapi_olla_etta (0)
      jono olla_vuan ("")
      pisteet olla_vuan (0)
      viive olla_vuan (650)
      edellinen olla_vuan (0)
      antaa_olla
    suattaapi_olla_etta (5)
      valo olla_vuan (ynnee (lottovoittaja (4), 1))
      aina_vuan (sama_se (valo, edellinen))
        valo olla_vuan (ynnee (lottovoittaja (4), 1))
      eheheh
      edellinen olla_vuan (valo)
      jono olla_vuan (ynnee (jono, valo))
      viive olla_vuan (jakkaa (kertoo (viive, 985), 1000))
      nimittain (vahemman (viive, 170))
        suattaapi_olla_etta (1)
          viive olla_vuan (170)
      eheheh
      nimittain (vahemman (10, pituus (jono)))
        suattaapi_olla_etta (1)
          ohi olla_vuan (1)
          syy olla_vuan ("Jäit liikaa jäläkeen.")
      eheheh
      antaa_olla
    vuan_suattaapi_olla
      nimittain (sama_se (luvuksi (pala (jono, 0, 1)), tapahtuma))
        suattaapi_olla_etta (1)
          pisteet olla_vuan (ynnee (pisteet, 1))
          jono olla_vuan (pala (jono, 1, pituus (jono)))
          antaa_olla
        vuan_suattaapi_olla
          ohi olla_vuan (1)
          syy olla_vuan ("Viärä nappi.")
      eheheh
  eheheh

  tokasta (ynnee (ynnee ("jono ", jono), "\n"))
  tokasta (ynnee (ynnee ("pisteet ", pisteet), "\n"))
  tokasta (ynnee (ynnee ("viive ", viive), "\n"))
  tokasta (ynnee (ynnee ("edellinen ", edellinen), "\n"))
  tokasta (ynnee (ynnee ("valo ", valo), "\n"))
  tokasta (ynnee (ynnee ("ohi ", ohi), "\n"))

  nimittain (ohi)
    suattaapi_olla_etta (0)
      hapy_endko
  eheheh
  tokasta (ynnee (ynnee ("syy ", syy), "\n"))
  tokasta ("tuomio ")
  nimittain (jakkaa (pisteet, 25))
    suattaapi_olla_etta (0)
      helvata ("Voe rähmä. Uuno ois pärjänny paremmin sohvalta käsin.")
    suattaapi_olla_etta (1)
      helvata ("Kohtalainen. Sörsselssön nyökkää hyväksyvästi.")
    suattaapi_olla_etta (2)
      helvata ("Hyvä! Härski Hartikainen tarjoaa korjaamolla kahvit.")
    suattaapi_olla_etta (3)
      helvata ("Vuorineuvos Tuura on vaikuttunut, mikä on harvinaista.")
    vuan_suattaapi_olla
      helvata ("Kymppitonnin arvoinen suoritus!")
  eheheh
eheheh
