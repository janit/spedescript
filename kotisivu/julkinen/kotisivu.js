const ASKELIA = 50_000_000;
const sivu = document.getElementById("sivu");
const koodaa = new TextEncoder();
const pura = new TextDecoder();

let wasm;

const vie = (teksti) => {
  const tavut = koodaa.encode(teksti);
  const osoite = wasm.kotisivu_alloc(tavut.length);
  new Uint8Array(wasm.memory.buffer, osoite, tavut.length).set(tavut);
  return [osoite, tavut.length];
};

const tuo = (pituus) =>
  JSON.parse(pura.decode(new Uint8Array(wasm.memory.buffer, wasm.kotisivu_tulos(), pituus).slice()));

const haeSivu = (reitti) => {
  const [osoite, pituus] = vie(reitti);
  const vastaus = tuo(wasm.kotisivu_sivu(osoite, pituus));
  wasm.kotisivu_free(osoite, pituus);
  return vastaus;
};

const ajaOhjelma = (ohjelma, syote) => {
  const [ohjelmaOsoite, ohjelmaPituus] = vie(ohjelma);
  const [syoteOsoite, syotePituus] = vie(syote);
  const vastaus = tuo(
    wasm.kotisivu_aja(ohjelmaOsoite, ohjelmaPituus, syoteOsoite, syotePituus, ASKELIA, Math.random()),
  );
  wasm.kotisivu_free(ohjelmaOsoite, ohjelmaPituus);
  wasm.kotisivu_free(syoteOsoite, syotePituus);
  return vastaus;
};

const reitti = () => {
  const risu = location.hash.replace(/^#/, "");
  if (risu.startsWith("/")) {
    return risu;
  }
  return location.pathname.startsWith("/vikkelyyskoe") ? "/vikkelyyskoe" : "/";
};

let ekaSivu = true;

const nayta = () => {
  pysaytaPeli();
  const vastaus = haeSivu(reitti());
  sivu.innerHTML = vastaus.html;
  document.title = vastaus.otsikko;
  if (!ekaSivu) {
    window.scrollTo(0, 0);
    document.getElementById("sisalto")?.focus({ preventScroll: true });
  }
  ekaSivu = false;
  for (const nykyinen of sivu.querySelectorAll("nav [aria-current]")) {
    const rivi = nykyinen.closest("ol, nav");
    if (rivi && rivi.scrollWidth > rivi.clientWidth) {
      rivi.scrollLeft = nykyinen.offsetLeft - rivi.offsetLeft - (rivi.clientWidth - nykyinen.offsetWidth) / 2;
    }
  }
  const ennatys = peliRunko()?.querySelector(".peli-ennatys");
  if (ennatys) {
    ennatys.textContent = lueEnnatys();
  }
};

const aja = (ajo) => {
  const ohjelma = ajo.querySelector(".ajo-ohjelma").value;
  const syote = ajo.querySelector(".ajo-syote")?.value ?? "";
  const tulos = ajo.querySelector(".ajo-tulos");
  const tila = ajo.querySelector(".ajo-tila");
  const alku = performance.now();
  const vastaus = ajaOhjelma(ohjelma, syote);
  const kesto = Math.round(performance.now() - alku);
  tulos.hidden = false;
  tulos.textContent = vastaus.tulos;
  let rahma = true;
  if (vastaus.ok) {
    rahma = vastaus.koodi !== 0;
    tila.textContent = `Loppui koodilla ${vastaus.koodi}, ${kesto} ms.`;
  } else if (vastaus.rivi > 0) {
    tila.textContent = `Rivi ${vastaus.rivi}: ${vastaus.viesti}`;
  } else {
    tila.textContent = `Voe rähmä: ${vastaus.viesti}`;
  }
  tila.classList.toggle("rahma", rahma);
};

const PELIASKELIA = 200_000;
const SAVELET = [0, 392, 494, 587, 698];
const ENNATYSAVAIN = "spedescript-vikkelyyskoe-ennatys";

let peli = null;
let aanet = null;

const peliRunko = () => sivu.querySelector("[data-peli]");

const lueEnnatys = () => {
  try {
    return Number(localStorage.getItem(ENNATYSAVAIN)) || 0;
  } catch {
    return 0;
  }
};

const tallennaEnnatys = (pisteet) => {
  try {
    localStorage.setItem(ENNATYSAVAIN, String(pisteet));
  } catch {
    return;
  }
};

const piippaa = (taajuus, kesto) => {
  const runko = peliRunko();
  if (!runko?.querySelector("[data-peli-aani]")?.checked) {
    return;
  }
  const Aani = window.AudioContext || window.webkitAudioContext;
  if (!Aani) {
    return;
  }
  aanet ??= new Aani();
  const aani = aanet.createOscillator();
  const voimakkuus = aanet.createGain();
  aani.type = "square";
  aani.frequency.value = taajuus;
  voimakkuus.gain.setValueAtTime(0.06, aanet.currentTime);
  voimakkuus.gain.exponentialRampToValueAtTime(0.0001, aanet.currentTime + kesto);
  aani.connect(voimakkuus).connect(aanet.destination);
  aani.start();
  aani.stop(aanet.currentTime + kesto);
};

let varinaJonossa = 0;

const varahda = (kertoja = 1) => {
  if (navigator.vibrate) {
    navigator.vibrate(kertoja > 1 ? [30, 60, 30, 60, 120] : 12);
    return;
  }
  varinaJonossa = Math.max(varinaJonossa, kertoja);
};

const varahdaKytkimella = () => {
  const kertoja = varinaJonossa;
  varinaJonossa = 0;
  for (let kerta = 0; kerta < kertoja; kerta += 1) {
    const kytkin = document.createElement("input");
    kytkin.type = "checkbox";
    kytkin.setAttribute("switch", "");
    const nimio = document.createElement("label");
    nimio.hidden = true;
    nimio.append(kytkin);
    document.head.append(nimio);
    nimio.click();
    nimio.remove();
  }
};

function pysaytaPeli() {
  if (peli) {
    clearTimeout(peli.ajastin);
    clearTimeout(peli.sammutus);
  }
  peli = null;
}

const peliKerro = (teksti, rahma = false) => {
  const tila = peliRunko()?.querySelector(".peli-tila");
  if (tila) {
    tila.textContent = teksti;
    tila.classList.toggle("rahma", rahma);
  }
};

const peliVuoro = (tapahtuma) => {
  const runko = peliRunko();
  const ohjelma = sivu.querySelector(".peli-ohjelma").value;
  const syote = `${tapahtuma}\n${peli.jono}\n${peli.pisteet}\n${peli.viive}\n${peli.edellinen}\n`;
  const [ohjelmaOsoite, ohjelmaPituus] = vie(ohjelma);
  const [syoteOsoite, syotePituus] = vie(syote);
  const vastaus = tuo(
    wasm.kotisivu_aja(ohjelmaOsoite, ohjelmaPituus, syoteOsoite, syotePituus, PELIASKELIA, Math.random()),
  );
  wasm.kotisivu_free(ohjelmaOsoite, ohjelmaPituus);
  wasm.kotisivu_free(syoteOsoite, syotePituus);
  if (!vastaus.ok || vastaus.koodi !== 0) {
    const vika = vastaus.ok
      ? "pelin ohjelma päätyi voe rähmään"
      : vastaus.rivi > 0
        ? `pelin ohjelman rivi ${vastaus.rivi}: ${vastaus.viesti}`
        : vastaus.viesti;
    pysaytaPeli();
    runko.classList.remove("kaynnissa");
    peliKerro(`Voe rähmä: ${vika}`, true);
    return null;
  }
  const kentat = {};
  for (const rivi of vastaus.tulos.split("\n")) {
    const vali = rivi.indexOf(" ");
    if (vali > 0) {
      kentat[rivi.slice(0, vali)] = rivi.slice(vali + 1);
    }
  }
  peli.jono = kentat.jono ?? "";
  peli.pisteet = Number(kentat.pisteet) || 0;
  peli.viive = Math.max(60, Number(kentat.viive) || 650);
  peli.edellinen = Number(kentat.edellinen) || 0;
  runko.querySelector(".peli-pisteet").textContent = peli.pisteet;
  return kentat;
};

const peliLoppu = (kentat) => {
  const runko = peliRunko();
  const pisteet = peli.pisteet;
  pysaytaPeli();
  runko.classList.remove("kaynnissa");
  runko.classList.add("ohi");
  for (const nappi of runko.querySelectorAll("[data-nappi]")) {
    nappi.classList.remove("palaa");
  }
  piippaa(110, 0.6);
  const ennatys = lueEnnatys();
  let lisa = "";
  if (pisteet > ennatys) {
    tallennaEnnatys(pisteet);
    runko.querySelector(".peli-ennatys").textContent = pisteet;
    lisa = " Uusi ennätys!";
  }
  peliKerro(`${kentat.syy ?? "Peli loppui."} Sait ${pisteet} pistettä.${lisa}`, true);
  runko.querySelector(".peli-tuomio").textContent = kentat.tuomio ?? "";
  runko.querySelector("[data-peli-alku]").textContent = "Uudestaan";
};

const peliValo = () => {
  if (!peli) {
    return;
  }
  const kentat = peliVuoro(5);
  if (!kentat) {
    return;
  }
  const runko = peliRunko();
  const valo = Number(kentat.valo) || 0;
  clearTimeout(peli.sammutus);
  for (const nappi of runko.querySelectorAll("[data-nappi]")) {
    nappi.classList.toggle("palaa", Number(nappi.dataset.nappi) === valo);
  }
  piippaa(SAVELET[valo] ?? 440, 0.12);
  if (kentat.ohi === "1") {
    peliLoppu(kentat);
    return;
  }
  peli.sammutus = setTimeout(() => {
    for (const nappi of peliRunko()?.querySelectorAll("[data-nappi]") ?? []) {
      nappi.classList.remove("palaa");
    }
  }, Math.min(peli.viive * 0.7, 320));
  peli.ajastin = setTimeout(peliValo, peli.viive);
};

const peliAlku = () => {
  const runko = peliRunko();
  if (!runko) {
    return;
  }
  pysaytaPeli();
  peli = { jono: "", pisteet: 0, viive: 650, edellinen: 0, ajastin: 0, sammutus: 0 };
  if (!peliVuoro(0)) {
    return;
  }
  runko.classList.remove("ohi", "pieni");
  runko.classList.add("kaynnissa");
  runko.querySelector(".peli-tuomio").textContent = "";
  runko.querySelector(".peli-ennatys").textContent = lueEnnatys();
  peliKerro("Nyt mennään!");
  if (getComputedStyle(runko).position !== "fixed" && window.innerWidth < 640) {
    runko.scrollIntoView({ block: "start", behavior: "smooth" });
  }
  peli.ajastin = setTimeout(peliValo, 900);
};

const peliPaina = (numero) => {
  const runko = peliRunko();
  if (!runko || !peli) {
    return;
  }
  const nappi = runko.querySelector(`[data-nappi="${numero}"]`);
  nappi.classList.add("painettu");
  setTimeout(() => nappi.classList.remove("painettu"), 90);
  const kentat = peliVuoro(numero);
  varahda(kentat?.ohi === "1" ? 3 : 1);
  if (kentat?.ohi === "1") {
    peliLoppu(kentat);
  }
};

for (const nosto of ["touchend", "pointerup", "click"]) {
  sivu.addEventListener(nosto, (tapahtuma) => {
    if (varinaJonossa && tapahtuma.target.closest?.("[data-nappi]")) {
      varahdaKytkimella();
    }
  });
}

sivu.addEventListener("pointerdown", (tapahtuma) => {
  const nappi = tapahtuma.target.closest("[data-nappi]");
  if (nappi) {
    tapahtuma.preventDefault();
    peliPaina(Number(nappi.dataset.nappi));
  }
});

sivu.addEventListener("click", (tapahtuma) => {
  const ajoNappi = tapahtuma.target.closest("[data-aja]");
  if (ajoNappi) {
    aja(ajoNappi.closest(".ajo"));
    return;
  }
  if (tapahtuma.target.closest("[data-peli-alku]")) {
    peliAlku();
    return;
  }
  if (tapahtuma.target.closest("[data-peli-sulje]")) {
    peliRunko().classList.add("pieni");
    return;
  }
  const peliNappi = tapahtuma.target.closest("[data-nappi]");
  if (peliNappi && tapahtuma.detail === 0) {
    peliPaina(Number(peliNappi.dataset.nappi));
  }
});

const PELINAPPAIMET = { 1: 1, 2: 2, 3: 3, 4: 4, d: 1, f: 2, j: 3, k: 4 };

document.addEventListener("keydown", (tapahtuma) => {
  if (!peliRunko() || tapahtuma.repeat || tapahtuma.ctrlKey || tapahtuma.metaKey || tapahtuma.altKey) {
    return;
  }
  const kohde = tapahtuma.target;
  if (kohde instanceof HTMLTextAreaElement || kohde instanceof HTMLInputElement) {
    return;
  }
  if (tapahtuma.key === "Escape" && !peli) {
    peliRunko().classList.add("pieni");
    return;
  }
  const numero = PELINAPPAIMET[tapahtuma.key.toLowerCase()];
  if (numero && peli) {
    tapahtuma.preventDefault();
    peliPaina(numero);
  } else if (tapahtuma.key === " " && !peli && !(kohde instanceof HTMLButtonElement)) {
    tapahtuma.preventDefault();
    peliAlku();
  }
});

sivu.addEventListener("keydown", (tapahtuma) => {
  const kentta = tapahtuma.target;
  if (!(kentta instanceof HTMLTextAreaElement)) {
    return;
  }
  const ajo = kentta.closest(".ajo");
  if (!ajo) {
    return;
  }
  if (tapahtuma.key === "Enter" && (tapahtuma.ctrlKey || tapahtuma.metaKey)) {
    tapahtuma.preventDefault();
    aja(ajo);
    return;
  }
  const pelkkaSarkain = tapahtuma.key === "Tab" && !tapahtuma.shiftKey && !tapahtuma.ctrlKey && !tapahtuma.metaKey && !tapahtuma.altKey;
  if (pelkkaSarkain && kentta.classList.contains("ajo-ohjelma")) {
    tapahtuma.preventDefault();
    kentta.setRangeText("  ", kentta.selectionStart, kentta.selectionEnd, "end");
  }
});

try {
  const wasmOsoite = new URL("./kotisivu.wasm", import.meta.url);
  wasmOsoite.search = new URL(import.meta.url).search;
  const { instance } = await WebAssembly.instantiateStreaming(fetch(wasmOsoite), {});
  wasm = instance.exports;
  window.addEventListener("hashchange", nayta);
  nayta();
} catch (virhe) {
  document.getElementById("odotus-tila").textContent =
    `Voe rähmä: sivu ei lähtenyt käyntiin (${virhe.message}). Selaimessa pitää olla WebAssembly, ja sivu pitää avata palvelimen kautta.`;
  throw virhe;
}
