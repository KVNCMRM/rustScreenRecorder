const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const licenseView = document.getElementById("license-view");
const appView = document.getElementById("app-view");
const licenseText = document.getElementById("license-text");
const acceptBtn = document.getElementById("accept-btn");

const durationInput = document.getElementById("duration");
const deviceInput = document.getElementById("device");
const listDevicesBtn = document.getElementById("list-devices-btn");
const recordScreenBtn = document.getElementById("record-screen-btn");
const recordScreenMicBtn = document.getElementById("record-screen-mic-btn");
const recordAudioBtn = document.getElementById("record-audio-btn");
const stopBtn = document.getElementById("stop-btn");
const statusText = document.getElementById("status-text");
const log = document.getElementById("log");

function appendLog(text) {
  log.textContent += `${text}\n`;
  log.scrollTop = log.scrollHeight;
}

function setRecording(isRecording) {
  for (const btn of [recordScreenBtn, recordScreenMicBtn, recordAudioBtn]) {
    btn.disabled = isRecording;
  }
  stopBtn.disabled = !isRecording;
  statusText.textContent = isRecording ? "Kaydediliyor…" : "Hazır.";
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

listDevicesBtn.addEventListener("click", async () => {
  try {
    const text = await invoke("list_devices");
    appendLog(text);
  } catch (err) {
    appendLog(`Hata: ${err}`);
  }
});

recordScreenBtn.addEventListener("click", () => {
  setRecording(true);
  invoke("start_record_screen", { duration: parsedDuration(), audio: null });
});

recordScreenMicBtn.addEventListener("click", () => {
  setRecording(true);
  invoke("start_record_screen", {
    duration: parsedDuration(),
    audio: parsedDevice(),
  });
});

recordAudioBtn.addEventListener("click", () => {
  setRecording(true);
  invoke("start_record_audio", {
    duration: parsedDuration(),
    device: parsedDevice(),
  });
});

stopBtn.addEventListener("click", () => {
  invoke("stop_recording");
});

listen("recording-finished", (event) => {
  setRecording(false);
  appendLog(`Kaydedildi: ${event.payload}`);
});

listen("recording-error", (event) => {
  setRecording(false);
  appendLog(`Hata: ${event.payload}`);
});

init();
