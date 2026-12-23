import { readFile } from "node:fs/promises";
import { lataaSpede } from "./spedescript.js";

const juuri = new URL("../", import.meta.url);
const lue = (polku) => readFile(new URL(polku, juuri), "utf8");

const OHJELMAT = [
  ["test.cpp", "esimerkit/test.tulos", 0],
  ["esimerkit/aivopieru.cpp", "esimerkit/aivopieru.tulos", 0],
  ["esimerkit/alkuluvut.cpp", "esimerkit/alkuluvut.tulos", 0],
  ["esimerkit/fibonacci.cpp", "esimerkit/fibonacci.tulos", 0],
  ["esimerkit/kuulemma.cpp", "esimerkit/kuulemma.tulos", 0],
  ["esimerkit/uunoturhapuro.cpp", "esimerkit/uunoturhapuro.tulos", 0],
  ["esimerkit/muisti.cpp", "esimerkit/muisti.tulos", 0],
  ["esimerkit/vikkelyyskoe.cpp", "esimerkit/vikkelyyskoe.tulos", 0],
  ["esimerkit/kymppitonni.cpp", "esimerkit/kymppitonni.tulos", 0],
  ["tests/reunat/spede.cpp", "tests/reunat/spede.tulos", 0],
  ["tests/reunat/eivoittoa.cpp", "tests/reunat/eivoittoa.tulos", 1],
  ["tests/reunat/jiannosnollalla.cpp", "tests/reunat/jiannosnollalla.tulos", 1],
  ["tests/reunat/kulku.cpp", "tests/reunat/kulku.tulos", 1],
  ["tests/reunat/laskenta.cpp", "tests/reunat/laskenta.tulos", 0],
  ["tests/reunat/nollalla.cpp", "tests/reunat/nollalla.tulos", 1],
  ["tests/reunat/syote.cpp", "tests/reunat/syote.tulos", 0],
  ["tests/reunat/tekstit.cpp", "tests/reunat/tekstit.tulos", 0],
];

const spede = await lataaSpede(await readFile(new URL("./spedescript.wasm", import.meta.url)));
let rahmia = 0;
const tarkista = (nimi, ehto) => {
  if (!ehto) {
    rahmia += 1;
    console.error(`Voe rähmä: ${nimi}`);
  }
};

for (const [ohjelma, odotettu, koodi] of OHJELMAT) {
  const syote = await lue(ohjelma.replace(/\.cpp$/, ".syote")).catch(() => "Härski Hartikainen\n");
  const vastaus = spede.aja(await lue(ohjelma), { syote });
  tarkista(ohjelma, vastaus.ok && vastaus.tulos === (await lue(odotettu)) && vastaus.koodi === koodi);
}

const INCLUDE = '#include "spedescriptlib.hpp"\n';
const virhe = spede.aja(`${INCLUDE}suottaapi int olla_vuan (1)\n`);
tarkista("virheessä on rivi", !virhe.ok && virhe.rivi === 2 && virhe.viesti.includes("int"));
const ikuinen = spede.aja(`${INCLUDE}suottaapi olla\n  aina_vuan (1)\n    tokasta ("a\\"\\\\\\t")\n  eheheh\neheheh\n`, { askelia: 10 });
tarkista("ikuinen ohjelma loppuu", !ikuinen.ok && ikuinen.rivi === 0 && ikuinen.tulos.startsWith('a"\\\ta"'));

if (rahmia > 0) {
  process.exit(1);
}
console.log(`${OHJELMAT.length + 2} tarkistusta, ei rähmiä`);
