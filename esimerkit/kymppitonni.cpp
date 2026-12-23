#include "spedescriptlib.hpp"

// Kymppitonni. Oikeesta vastauksesta potti tuplaantuu, väärästä tulee voe rähmä.

suottaapi potti olla_vuan (jakkaa (kymppitonni, 4))
suottaapi kysymys olla_vuan (1)
suattaapi vastaus olla_vuan ("")
suattaapi oikea olla_vuan ("")

suottaapi olla
  aina_vuan (vahemman (kysymys, 3))
    nimittain (kysymys)
      suattaapi_olla_etta (1)
        tokasta ("Kuka on Uunon appiukko? ")
        oikea olla_vuan ("Tuura")
        antaa_olla
      suattaapi_olla_etta (2)
        tokasta ("Kenen kanssa Sörsselssön korjaa autoja? ")
        oikea olla_vuan ("Hartikainen")
    eheheh
    vastaus olla_vuan (kuulemma)
    tokasta (ynnee (vastaus, "\n"))
    nimittain (sama_se (vastaus, oikea))
      suattaapi_olla_etta (0)
        tokasta (ynnee (ynnee ("Oikea vastaus olis ollu ", oikea), ".\n"))
        voe_rahma
    eheheh
    potti olla_vuan (tupla_uuno (potti))
    tokasta (ynnee (ynnee ("Oikein! Potissa on ", potti), " mk.\n"))
    kysymys olla_vuan (ynnee (kysymys, 1))
  eheheh
  nimittain (sama_se (potti, kymppitonni))
    suattaapi_olla_etta (1)
      tokasta ("Kymppitonni tuli!\n")
      hapy_endko
  eheheh
  voe_rahma
eheheh
