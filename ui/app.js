const byId = id => document.getElementById(id);
let running = false, pending = false;

// Button clicks and status polls share one Tauri command. A successful start
// first returns "Starting". Later polls pick up the listening URL or an error.
async function update(action) {
  if (pending) return;
  pending = true;
  try {
    const message = await window.__TAURI__.core.invoke("control", { action });
    running = message.startsWith("http://");
    const starting = message === "Starting";

    byId("state").textContent = running ? "Running" : starting ? "Starting…" : "Stopped";
    byId("info").textContent = message === "Stopped" ? "Start to allow desktop control over Tailscale." : message;
    document.body.classList.toggle("live", running);
    byId("power").textContent = running || starting ? "Stop server" : "Start server";
    byId("power").disabled = false;
    byId("config").disabled = !running;
  } catch (error) {
    byId("info").textContent = String(error);
  } finally { pending = false; }
}

byId("power").onclick = () => update(byId("power").textContent === "Stop server" ? "stop" : "start");
byId("config").onclick = () => update("open_config");

update("status");
setInterval(() => update("status"), 900);
