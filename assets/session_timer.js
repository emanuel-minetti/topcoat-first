function updateSessionTimer() {
  const timer = document.querySelector("[data-expires-at]");
  if (!timer) return;

  const expiresAt = Number(timer.dataset.expiresAt);
  if (!Number.isFinite(expiresAt)) return;

  const remainingMs = Math.max(0, expiresAt - Date.now());
  const minutes = Math.ceil(remainingMs / 60_000);
  timer.textContent = `${minutes}`;
}

updateSessionTimer();
window.setInterval(updateSessionTimer, 1_000);
document.addEventListener("visibilitychange", updateSessionTimer);
window.addEventListener("focus", updateSessionTimer);
window.addEventListener("pageshow", updateSessionTimer);