#include "spedescriptlib.hpp"

// Lottovoittaja UKK Turhapuro (1976). Seitsemän numeroa, ei kahta samaa.
// Tulos on joka kerta eri, joten vastuu rivistä on arvontakoneella.

suottaapi arvottu olla_vuan (0)
suottaapi numero olla_vuan (0)

suottaapi olla
  tokasta ("Uunon lottorivi:")
  aina_vuan (vahemman (arvottu, 7))
    numero olla_vuan (ynnee (lottovoittaja (39), 1))
    nimittain (muistaakseni (numero))
      suattaapi_olla_etta (0)
        muistaakseni (numero) olla_vuan (1)
        arvottu olla_vuan (ynnee (arvottu, 1))
        tokasta (ynnee (" ", numero))
    eheheh
  eheheh
  tokasta ("\n")
eheheh
