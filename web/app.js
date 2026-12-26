import init, { count_bytes, count_text } from "./pkg/cli_wc.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const inputEl = document.getElementById("inputText");
const sourceLabelEl = document.getElementById("sourceLabel");
const bufSizeEl = document.getElementById("bufSize");
const chunkBadgeEl = document.getElementById("chunkBadge");
const flagL = document.getElementById("flagL");
const flagW = document.getElementById("flagW");
const flagM = document.getElementById("flagM");
const flagC = document.getElementById("flagC");
const mLines = document.getElementById("mLines");
const mWords = document.getElementById("mWords");
const mChars = document.getElementById("mChars");
const mBytes = document.getElementById("mBytes");
const fileInput = document.getElementById("fileInput");

let rawBytes = null;
let sourceName = "stdin";
let wasmReady = false;

const PRESETS = {
  ascii: {
    name: "ascii.txt",
    text: "hello world\nsecond   line\twith tabs\nthird line without trailing newline",
    bytes: null,
  },
  utf8: {
    name: "unicode.txt",
    text: "🦀 rust café 日本語\nnaïve façade résumé\n",
    bytes: null,
  },
  binary: {
    name: "binary.bin",
    text: "[raw bytes: 0xFF 0xFE 0x20 'a' 'b' '\\n']",
    bytes: new Uint8Array([0xff, 0xfe, 0x20, 0x61, 0x62, 0x0a]),
  },
  empty: {
    name: "empty.txt",
    text: "",
    bytes: null,
  },
};

function runWc() {
  if (!wasmReady) {
    return;
  }
  const l = flagL.checked;
  const w = flagW.checked;
  const m = flagM.checked;
  const c = flagC.checked;
  const buf = Number(bufSizeEl.value) || 65536;

  const json = rawBytes
    ? count_bytes(rawBytes, l, w, m, c, buf)
    : count_text(inputEl.value, l, w, m, c, buf);
  const res = JSON.parse(json);

  mLines.textContent = res.lines.toLocaleString();
  mWords.textContent = res.words.toLocaleString();
  mChars.textContent = res.chars.toLocaleString();
  mBytes.textContent = res.bytes.toLocaleString();
  chunkBadgeEl.textContent = `${res.chunks} chunk${res.chunks === 1 ? "" : "s"} @ ${res.buf_size} B`;

  const flagStr = res.flags ? `-${res.flags}` : "";
  const label = rawBytes ? sourceName : "";
  const cmd = [`$ cli-wc`, flagStr, label].filter(Boolean).join(" ");

  const lines = [
    cmd,
    rawBytes ? `${res.formatted} ${sourceName}` : res.formatted,
    "",
    "--- stream summary ---",
    `mode        : ${rawBytes ? "raw bytes (non-UTF-8 safe)" : "UTF-8 text"}`,
    `buffer size : ${res.buf_size} bytes`,
    `chunks read : ${res.chunks}`,
    `utf-8 delta : ${res.bytes - res.chars} extra byte(s) over char count`,
  ];
  terminalEl.textContent = lines.join("\n");
}

for (const btn of document.querySelectorAll("[data-preset]")) {
  btn.addEventListener("click", () => {
    const preset = PRESETS[btn.dataset.preset];
    if (!preset) return;
    rawBytes = preset.bytes;
    sourceName = preset.name;
    inputEl.value = preset.text;
    inputEl.readOnly = rawBytes !== null;
    sourceLabelEl.textContent = rawBytes
      ? `(raw binary preset: ${preset.name})`
      : `(preset: ${preset.name})`;
    runWc();
  });
}

inputEl.addEventListener("input", () => {
  if (rawBytes !== null) return;
  sourceName = "stdin";
  sourceLabelEl.textContent = "(text input)";
  runWc();
});

for (const el of [flagL, flagW, flagM, flagC, bufSizeEl]) {
  el.addEventListener("change", runWc);
}

document.getElementById("runBtn").addEventListener("click", runWc);

fileInput.addEventListener("change", async (e) => {
  const file = e.target.files?.[0];
  if (!file) return;
  const buf = new Uint8Array(await file.arrayBuffer());
  rawBytes = buf;
  sourceName = file.name;
  inputEl.readOnly = true;
  inputEl.value = `[loaded ${file.name} — ${buf.byteLength.toLocaleString()} raw bytes]`;
  sourceLabelEl.textContent = `(uploaded file: ${file.name})`;
  runWc();
});

async function boot() {
  try {
    await init();
    wasmReady = true;
    statusEl.textContent = "Rust WASM Ready";
    statusEl.classList.add("ready");
    runWc();
  } catch (err) {
    statusEl.textContent = "WASM Load Error";
    terminalEl.textContent = `Failed to initialize cli-wc WASM module:\n${err}`;
  }
}

boot();
