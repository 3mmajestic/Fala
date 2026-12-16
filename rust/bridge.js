// Compatibility adapter for the existing Fala UI. No Python backend.
(() => {
  const invoke = (cmd, args = {}) => window.__TAURI__.core.invoke(cmd, args);
  window.pywebview = { api: {
    state: (includeLogs = false) => invoke("snapshot", { includeLogs }),
    folder: () => invoke("choose_folder"),
    reveal: (index) => invoke("reveal", { index }),
    find: (query, source) => invoke("find_items", { query, source }),
    cancel: () => invoke("cancel"),
    start: (indices, codec, quality, tags) => invoke("start", { indices, codec, quality, tags }),
    retry_failed: () => invoke("retry_failed"),
  }};
  window.dispatchEvent(new Event("pywebviewready"));
})();
