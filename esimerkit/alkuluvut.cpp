#include "spedescriptlib.hpp"

// Alkuluvut alle sadan. Suattaapi olla alkuluku, vuan suattaapi olla olemattakii.

suottaapi n olla_vuan (2)
suottaapi jakaja olla_vuan (2)
suottaapi suattaapi_olla_alkuluku olla_vuan (1)

suottaapi olla
  aina_vuan (vahemman (n, 100))
    jakaja olla_vuan (2)
    suattaapi_olla_alkuluku olla_vuan (1)
    aina_vuan (seka (suattaapi_olla_alkuluku, ei_oo (vahemman (n, kertoo (jakaja, jakaja)))))
      nimittain (jiannos (n, jakaja))
        suattaapi_olla_etta (0)
          suattaapi_olla_alkuluku olla_vuan (0)
      eheheh
      jakaja olla_vuan (ynnee (jakaja, 1))
    eheheh
    nimittain (suattaapi_olla_alkuluku)
      suattaapi_olla_etta (1)
        tokasta (ynnee (n, " "))
    eheheh
    n olla_vuan (ynnee (n, 1))
  eheheh
  tokasta ("\n")
eheheh
