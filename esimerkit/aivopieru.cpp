#include "spedescriptlib.hpp"

// Aivopierutulkki. Jos tämä toimii, SpedeScript on Turing-täydellinen.
// Vastuu todistuksen pitävyydestä on kääntäjällä.

suattaapi ohjelma olla_vuan (">++++++++[<++++++++++>-]<++++++.>++[<++++++++++>-]<+++++.----------.>++++++[<---------->-]<---------.>++++++++[<++++++++++>-]<++.>+[<---------->-]<-------.+++++++.+++++.------------.>++++++[<---------->-]<----.>++[<---------->-]<---.")
suattaapi syote olla_vuan ("")
suottaapi kuultu olla_vuan (0)
suottaapi kohta olla_vuan (0)
suottaapi nauha olla_vuan (0)
suottaapi syvyys olla_vuan (0)

suottaapi olla
  aina_vuan (vahemman (kohta, pituus (ohjelma)))
    nimittain (koodi (pala (ohjelma, kohta, 1)))
      suattaapi_olla_etta (62)
        nauha olla_vuan (ynnee (nauha, 1))
        antaa_olla
      suattaapi_olla_etta (60)
        nauha olla_vuan (vahentee (nauha, 1))
        antaa_olla
      suattaapi_olla_etta (43)
        muistaakseni (nauha) olla_vuan (jiannos (ynnee (muistaakseni (nauha), 1), 256))
        antaa_olla
      suattaapi_olla_etta (45)
        muistaakseni (nauha) olla_vuan (jiannos (ynnee (muistaakseni (nauha), 255), 256))
        antaa_olla
      suattaapi_olla_etta (46)
        tokasta (merkki (muistaakseni (nauha)))
        antaa_olla
      suattaapi_olla_etta (44)
        nimittain (kuultu)
          suattaapi_olla_etta (0)
            syote olla_vuan (kuulemma)
            kuultu olla_vuan (1)
        eheheh
        muistaakseni (nauha) olla_vuan (jiannos (koodi (syote), 256))
        syote olla_vuan (pala (syote, 1, pituus (syote)))
        antaa_olla
      suattaapi_olla_etta (91)
        nimittain (muistaakseni (nauha))
          suattaapi_olla_etta (0)
            syvyys olla_vuan (1)
            aina_vuan (syvyys)
              kohta olla_vuan (ynnee (kohta, 1))
              nimittain (koodi (pala (ohjelma, kohta, 1)))
                suattaapi_olla_etta (91)
                  syvyys olla_vuan (ynnee (syvyys, 1))
                  antaa_olla
                suattaapi_olla_etta (93)
                  syvyys olla_vuan (vahentee (syvyys, 1))
                  antaa_olla
                suattaapi_olla_etta (0)
                  voe_rahma
              eheheh
            eheheh
        eheheh
        antaa_olla
      suattaapi_olla_etta (93)
        nimittain (ei_oo (muistaakseni (nauha)))
          suattaapi_olla_etta (0)
            syvyys olla_vuan (1)
            aina_vuan (syvyys)
              kohta olla_vuan (vahentee (kohta, 1))
              nimittain (vahemman (kohta, 0))
                suattaapi_olla_etta (1)
                  voe_rahma
              eheheh
              nimittain (koodi (pala (ohjelma, kohta, 1)))
                suattaapi_olla_etta (93)
                  syvyys olla_vuan (ynnee (syvyys, 1))
                  antaa_olla
                suattaapi_olla_etta (91)
                  syvyys olla_vuan (vahentee (syvyys, 1))
                  antaa_olla
              eheheh
            eheheh
        eheheh
        antaa_olla
    eheheh
    kohta olla_vuan (ynnee (kohta, 1))
  eheheh
eheheh
