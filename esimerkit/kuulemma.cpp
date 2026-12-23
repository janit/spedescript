#include "spedescriptlib.hpp"

// Kysyy nimen ja sanoo sen takaperin. Jos ei kuulu mittään, voe rähmä.

suattaapi nimi olla_vuan ("")
suattaapi takaperin olla_vuan ("")
suottaapi i olla_vuan (0)

suottaapi olla
  tokasta ("Kukas sinä oot? ")
  nimi olla_vuan (kuulemma)
  nimittain (pituus (nimi))
    suattaapi_olla_etta (0)
      voe_rahma
  eheheh
  i olla_vuan (pituus (nimi))
  aina_vuan (i)
    i olla_vuan (vahentee (i, 1))
    takaperin olla_vuan (ynnee (takaperin, pala (nimi, i, 1)))
  eheheh
  tokasta (ynnee (ynnee ("Terve, ", nimi), "! Takaperin sinä oot kuulemma "))
  tokasta (ynnee (takaperin, ".\n"))
eheheh
