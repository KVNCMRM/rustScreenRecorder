const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const licenseView = document.getElementById("license-view");
const appView = document.getElementById("app-view");
const licenseText = document.getElementById("license-text");
const acceptBtn = document.getElementById("accept-btn");

const durationInput = document.getElementById("duration");
const deviceInput = document.getElementById("device");
const micEnabled = document.getElementById("mic-enabled");
const listDevicesBtn = document.getElementById("list-devices-btn");
const recordScreenBtn = document.getElementById("record-screen-btn");
const recordAudioBtn = document.getElementById("record-audio-btn");
const statusText = document.getElementById("status-text");
const toggleLogBtn = document.getElementById("toggle-log-btn");
const log = document.getElementById("log");

let activeMode = null; // null | "screen" | "audio"

function appendLog(text) {
  log.textContent += `${text}\n`;
  log.scrollTop = log.scrollHeight;
}

function setState(mode) {
  activeMode = mode;
  recordScreenBtn.textContent = mode === "screen" ? "Durdur" : "Kaydet";
  recordAudioBtn.textContent = mode === "audio" ? "Durdur" : "Sadece Ses";
  recordScreenBtn.classList.toggle("danger", mode === "screen");
  recordScreenBtn.classList.toggle("primary", mode !== "screen");
  recordAudioBtn.classList.toggle("danger", mode === "audio");
  recordAudioBtn.classList.toggle("primary", mode !== "audio");
  recordScreenBtn.disabled = mode === "audio";
  recordAudioBtn.disabled = mode === "screen";
  statusText.textContent = mode === null ? "Hazır." : "Kaydediliyor…";
}

function parsedDuration() {
  const raw = durationInput.value.trim();
  if (raw === "") return null;
  const n = Number.parseInt(raw, 10);
  return Number.isFinite(n) && n > 0 ? n : null;
}

function parsedDevice() {
  const raw = deviceInput.value.trim();
  return raw === "" ? null : raw;
}

async function init() {
  const accepted = await invoke("is_license_accepted");
  if (accepted) {
    appView.classList.remove("hidden");
  } else {
    licenseText.textContent = await invoke("get_license_text");
    licenseView.classList.remove("hidden");
  }
}

acceptBtn.addEventListener("click", async () => {
  await invoke("accept_license");
  licenseView.classList.add("hidden");
  appView.classList.remove("hidden");
});

toggleLogBtn.addEventListener("click", () => {
  const nowHidden = log.classList.toggle("hidden");
  toggleLogBtn.textContent = nowHidden ? "Günlüğü Göster" : "Günlüğü Gizle";
});

listDevicesBtn.addEventListener("click", async () => {
  try {
    const text = await invoke("list_devices");
    appendLog(text);
  } catch (err) {
    appendLog(`Hata: ${err}`);
  }
});

recordScreenBtn.addEventListener("click", () => {
  if (activeMode === "screen") {
    invoke("stop_recording");
    return;
  }
  if (activeMode !== null) return;
  setState("screen");
  invoke("start_record_screen", {
    duration: parsedDuration(),
    audio: micEnabled.checked ? parsedDevice() : null,
  });
});

recordAudioBtn.addEventListener("click", () => {
  if (activeMode === "audio") {
    invoke("stop_recording");
    return;
  }
  if (activeMode !== null) return;
  setState("audio");
  invoke("start_record_audio", {
    duration: parsedDuration(),
    device: parsedDevice(),
  });
});

listen("recording-finished", (event) => {
  setState(null);
  appendLog(`Kaydedildi: ${event.payload}`);
});

listen("recording-error", (event) => {
  setState(null);
  appendLog(`Hata: ${event.payload}`);
});

init();
