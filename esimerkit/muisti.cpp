#include "spedescriptlib.hpp"

// Uuno Turhapuro menettää muistinsa (1982) ja muisti palailee pätkittäin (1983).

suottaapi vaimo olla_vuan (1)
suottaapi appiukko olla_vuan (2)
suottaapi velat olla_vuan (3)

suottaapi olla
  muistaakseni (vaimo) olla_vuan (1)
  muistaakseni (appiukko) olla_vuan (1)
  muistaakseni (velat) olla_vuan (kymppitonni)
  tokasta (ynnee (ynnee ("Uuno muistaa velkansa: ", muistaakseni (velat)), " mk\n"))

  menettaa_muistinsa
  tokasta (ynnee (ynnee ("Uuno sai kolauksen. Velkoja muistaakseni ", muistaakseni (velat)), " mk\n"))

  muistaakseni (velat) olla_vuan (5)
  tokasta ("Hartikainen muistuttaa vitosesta.\n")

  muisti_palailee_patkittain
  tokasta (ynnee (ynnee ("Muisti palailee. Vaimo on: ", muistaakseni (vaimo)), "\n"))
  tokasta (ynnee (ynnee ("Appiukko on: ", muistaakseni (appiukko)), "\n"))
  tokasta (ynnee (ynnee ("Velkoja on kuitenkin vuan ", muistaakseni (velat)), " mk, koska sen Uuno ehti jo muistaa toisin.\n"))
eheheh
