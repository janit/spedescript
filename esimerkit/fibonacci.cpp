#include "spedescriptlib.hpp"

// Fibonaccin luvut muistista. Muistaakseni ne mäni näin.

suottaapi i olla_vuan (2)

suottaapi olla
  muistaakseni (0) olla_vuan (0)
  muistaakseni (1) olla_vuan (1)
  aina_vuan (vahemman (i, 93))
    muistaakseni (i) olla_vuan (ynnee (muistaakseni (vahentee (i, 1)), muistaakseni (vahentee (i, 2))))
    i olla_vuan (ynnee (i, 1))
  eheheh
  i olla_vuan (0)
  aina_vuan (vahemman (i, 93))
    tokasta (ynnee (ynnee (ynnee ("fib(", i), ") = "), muistaakseni (i)))
    tokasta ("\n")
    i olla_vuan (ynnee (i, 10))
  eheheh
  aina_vuan (1)
    helvata (ynnee ("ja sitten mittari pyörähtää ympäri: ", ynnee (muistaakseni (92), muistaakseni (91))))
  eheheh
eheheh
