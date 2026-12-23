#include "spedescriptlib.hpp"
suattaapi rivi olla_vuan (kuulemma)
suottaapi summa olla_vuan (luvuksi (rivi))
suottaapi olla
  aina_vuan (pituus (rivi))
    rivi olla_vuan (kuulemma)
    summa olla_vuan (ynnee (summa, luvuksi (rivi)))
    muistaakseni (summa) olla_vuan (ynnee (muistaakseni (summa), 1))
  eheheh
  tokasta (ynnee (ynnee ("summa ", summa), ynnee (" ", muistaakseni (60))))
  tokasta (ynnee (ynnee (" [", kuulemma), "]\n"))
eheheh
