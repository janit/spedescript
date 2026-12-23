const OLETUSASKELET = 50_000_000;

export async function lataaSpede(lahde = new URL("./spedescript.wasm", import.meta.url)) {
  const { instance } =
    lahde instanceof ArrayBuffer || ArrayBuffer.isView(lahde)
      ? await WebAssembly.instantiate(lahde, {})
      : await WebAssembly.instantiateStreaming(fetch(lahde), {});
  const wasm = instance.exports;
  const koodaa = new TextEncoder();
  const pura = new TextDecoder();

  const vie = (teksti) => {
    const tavut = koodaa.encode(teksti);
    const osoite = wasm.spede_alloc(tavut.length);
    new Uint8Array(wasm.memory.buffer, osoite, tavut.length).set(tavut);
    return [osoite, tavut.length];
  };

  const aja = (ohjelma, { syote = "", askelia = OLETUSASKELET, arvonta = Math.random() } = {}) => {
    const [ohjelmaOsoite, ohjelmaPituus] = vie(String(ohjelma));
    const [syoteOsoite, syotePituus] = vie(String(syote));
    const pituus = wasm.spede_run(ohjelmaOsoite, ohjelmaPituus, syoteOsoite, syotePituus, askelia, arvonta);
    wasm.spede_free(ohjelmaOsoite, ohjelmaPituus);
    wasm.spede_free(syoteOsoite, syotePituus);
    const tavut = new Uint8Array(wasm.memory.buffer, wasm.spede_result(), pituus).slice();
    return JSON.parse(pura.decode(tavut));
  };

  return { aja };
}
