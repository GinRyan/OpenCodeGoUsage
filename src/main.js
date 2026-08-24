import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

const $ = (sel) => document.querySelector(sel);

const WINDOW_LABELS = {
  rolling: "滚动额度",
  weekly: "周额度",
  monthly: "月额度",
};

let currentTheme = "auto";
let hideErrorTimer = null;

function applyTheme(theme) {
  currentTheme = theme || "auto";
  let resolved = currentTheme;
  if (resolved === "auto") {
    resolved = window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  document.documentElement.setAttribute("data-theme", resolved);
}

function formatResetTime(iso) {
  if (!iso) return "";
  const d = new Date(iso);
  if (isNaN(d.getTime())) return "";
  const now = new Date();
  const sameDay =
    d.getFullYear() === now.getFullYear() &&
    d.getMonth() === now.getMonth() &&
    d.getDate() === now.getDate();
  if (sameDay) {
    const hh = String(d.getHours()).padStart(2, "0");
    const mm = String(d.getMinutes()).padStart(2, "0");
    return `重置于 ${hh}:${mm}`;
  }
  return `重置于 ${d.getMonth() + 1}月${d.getDate()}日`;
}

function remainingText(iso) {
  if (!iso) return "";
  const d = new Date(iso);
  if (isNaN(d.getTime())) return "";
  const diff = d.getTime() - Date.now();
  if (diff < 0) return "已重置";
  const ONE_DAY = 86400000;
  if (diff < ONE_DAY) {
    const hours = Math.max(1, Math.floor(diff / 3600000));
    return `还剩 ${hours} 小时`;
  }
  return `还剩 ${Math.ceil(diff / ONE_DAY)} 天`;
}

function formatResetLong(iso) {
  if (!iso) return "";
  const d = new Date(iso);
  if (isNaN(d.getTime())) return "";
  return d.toLocaleString("zh-CN", { hour12: false });
}

function formatUpdatedAt(ms) {
  if (!ms) return "尚未查询";
  const d = new Date(Number(ms));
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  const ss = String(d.getSeconds()).padStart(2, "0");
  return `上次更新 ${hh}:${mm}:${ss}`;
}

function progressClass(p) {
  if (p < 50) return "";
  if (p < 80) return "mid";
  return "high";
}

function renderUsage(data) {
  $("#setup-card").classList.add("hidden");
  $("#usage-view").classList.remove("hidden");

  const list = $("#windows-list");
  list.innerHTML = "";
  const windows = data.windows || [];
  if (!windows.length) {
    const empty = document.createElement("div");
    empty.className = "win-card";
    empty.innerHTML = '<div class="win-name">字段未识别</div><div class="win-reset">接口返回中没有可识别的用量窗口</div>';
    list.appendChild(empty);
  }
  for (const w of windows) {
    const card = document.createElement("div");
    card.className = "win-card";
    if (w.status && w.status !== "ok") card.classList.add("warn");

    const pct = w.percent;
    const pctText = typeof pct === "number" ? `${Math.round(pct * 10) / 10}%` : "—";
    const pctVal = typeof pct === "number" ? Math.max(0, Math.min(100, pct)) : 0;
    const statusBadge = w.status && w.status !== "ok" ? `<span class="win-status">状态异常(${escapeHtml(String(w.status))})</span>` : "";
    const resetParts = [];
    if (w.resets_at) {
      const t = formatResetTime(w.resets_at);
      if (t) resetParts.push(t);
      const r = remainingText(w.resets_at);
      if (r) resetParts.push(r);
    }
    const resetText = resetParts.length ? `<div class="win-reset">${resetParts.join(" · ")}</div>` : "";
    const absParts = [];
    if (w.absolute && typeof w.absolute === "object") {
      if (typeof w.absolute.remaining === "number") absParts.push(`剩余 ${w.absolute.remaining}`);
      if (typeof w.absolute.used === "number") absParts.push(`已用 ${w.absolute.used}`);
      if (typeof w.absolute.total === "number") absParts.push(`总 ${w.absolute.total}`);
    }
    const absText = absParts.length ? `<div class="win-abs">${absParts.join(" · ")}</div>` : "";

    card.innerHTML = `
      <div class="win-head"><span class="win-name">${escapeHtml(w.label || w.key || "?")}</span>${statusBadge}</div>
      <div class="win-percent">${pctText}<span class="unit"> / ${typeof pct === "number" ? "已用" : ""}</span></div>
      <div class="progress"><div class="progress-bar ${progressClass(pctVal)}" style="width:${pctVal}%"></div></div>
      ${resetText}
      ${absText}
    `;
    list.appendChild(card);
  }

  $("#updated-at").textContent = formatUpdatedAt(data.fetched_at);
  if (data.raw) {
    $("#raw-json").textContent = JSON.stringify(data.raw, null, 2);
  }
}

function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
  }[c]));
}

function showError(msg) {
  const banner = $("#error-banner");
  $("#error-text").textContent = msg;
  banner.classList.remove("hidden");
  if (hideErrorTimer) clearTimeout(hideErrorTimer);
  hideErrorTimer = setTimeout(() => banner.classList.add("hidden"), 5000);
}

function showSetupError(msg) {
  $("#setup-error").textContent = msg;
  $("#setup-error").classList.remove("hidden");
}

async function refreshUsage() {
  try {
    const data = await invoke("query_usage");
    renderUsage(data);
  } catch (err) {
    // If key missing, show setup flow
    if (String(err).includes("未配置")) {
      $("#usage-view").classList.add("hidden");
      $("#setup-card").classList.remove("hidden");
      return;
    }
    showError(String(err).replace(/^Error:\s*/, ""));
  }
}

async function loadConfig() {
  const cfg = await invoke("get_config");
  applyTheme(cfg.theme || "auto");
  $("#auto-refresh").checked = !!cfg.auto_refresh;
  $("#refresh-interval").value = String(cfg.refresh_seconds || 600);
  $("#theme-select").value = cfg.theme || "auto";
  $("#key-status").textContent = cfg.has_key ? "已配置 ✓" : "未配置";
  if (!cfg.has_key) {
    $("#usage-view").classList.add("hidden");
    $("#setup-card").classList.remove("hidden");
  } else {
    $("#setup-card").classList.add("hidden");
    $("#usage-view").classList.remove("hidden");
    await refreshUsage();
  }
}

async function saveKey(key) {
  try {
    await invoke("set_config", {
      changes: { api_key: key, update_key: true },
    });
    $("#setup-card").classList.add("hidden");
    $("#usage-view").classList.remove("hidden");
    $("#setup-error").classList.add("hidden");
    $("#api-key-input").value = "";
    $("#key-status").textContent = "已配置 ✓";
    await refreshUsage();
  } catch (err) {
    showSetupError(String(err));
  }
}

function setupEvents() {
  // 拖拽：通过 JS 监听拖动区 mousedown，调用 Tauri startDragging() API
  // 这是最可靠的方式，不依赖 HTML 属性或透明窗口
  const dragArea = $("#drag-area");
  if (dragArea) {
    dragArea.addEventListener("mousedown", async (e) => {
      // 只有左键才能拖动
      if (e.button !== 0) return;
      e.preventDefault();
      try {
        const win = getCurrentWindow();
        await win.startDragging();
      } catch (err) {
        console.error("拖动失败:", err);
      }
    });
    // 支持触摸设备的拖动
    let touchStartX = 0;
    let touchStartY = 0;
    dragArea.addEventListener("touchstart", (e) => {
      const touch = e.touches[0];
      touchStartX = touch.clientX;
      touchStartY = touch.clientY;
    }, { passive: true });
    dragArea.addEventListener("touchmove", async (e) => {
      const touch = e.touches[0];
      const dx = touch.clientX - touchStartX;
      const dy = touch.clientY - touchStartY;
      // 移动超过阈值才触发拖动
      if (Math.abs(dx) > 5 || Math.abs(dy) > 5) {
        try {
          const win = getCurrentWindow();
          await win.startDragging();
        } catch (err) {
          console.error("触摸拖动失败:", err);
        }
      }
    }, { passive: true });
  }

  $("#setup-save").addEventListener("click", async () => {
    const key = $("#api-key-input").value.trim();
    if (!key) { showSetupError("请输入 API Key"); return; }
    await saveKey(key);
  });
  $("#api-key-input").addEventListener("keydown", (e) => {
    if (e.key === "Enter") $("#setup-save").click();
  });

  $("#btn-refresh").addEventListener("click", () => refreshUsage());

  $("#btn-minimize").addEventListener("click", () => invoke("hide_window"));
  $("#btn-quit").addEventListener("click", () => invoke("quit"));

  $("#btn-theme").addEventListener("click", async () => {
    const order = ["auto", "light", "dark"];
    const next = order[(order.indexOf(currentTheme) + 1) % order.length];
    await invoke("set_config", { changes: { theme: next } });
    applyTheme(next);
    $("#theme-select").value = next;
  });

  // 设置面板开/关：齿轮按钮和标题栏共用同一个开关逻辑，
  // 保证打开后一定能通过任意入口再次关闭
  function setSettingsOpen(open) {
    $("#detail-body").classList.toggle("hidden", !open);
    $("#usage-view").classList.toggle("settings-open", open);
    $("#detail-chevron").textContent = open ? "▴" : "▾";
  }
  function toggleSettings() {
    setSettingsOpen($("#detail-body").classList.contains("hidden"));
  }
  $("#btn-settings").addEventListener("click", () => {
    toggleSettings();
    $("#detail-toggle").scrollIntoView({ block: "nearest" });
  });
  $("#detail-toggle").addEventListener("click", () => {
    toggleSettings();
  });

  $("#auto-refresh").addEventListener("change", async (e) => {
    await invoke("set_config", { changes: { auto_refresh: e.target.checked } });
  });
  $("#refresh-interval").addEventListener("change", async (e) => {
    await invoke("set_config", { changes: { refresh_seconds: Number(e.target.value) } });
  });
  $("#theme-select").addEventListener("change", async (e) => {
    await invoke("set_config", { changes: { theme: e.target.value } });
    applyTheme(e.target.value);
  });

  $("#key-edit-toggle").addEventListener("click", () => {
    $("#key-edit").classList.toggle("hidden");
  });
  $("#key-save").addEventListener("click", async () => {
    const key = $("#new-key-input").value.trim();
    if (!key) { showError("请输入新的 API Key"); return; }
    await saveKey(key);
    $("#key-edit").classList.add("hidden");
    $("#new-key-input").value = "";
  });
  $("#key-clear").addEventListener("click", async () => {
    await invoke("set_config", { changes: { clear_key: true } });
    $("#key-status").textContent = "未配置";
    $("#key-edit").classList.add("hidden");
    $("#usage-view").classList.add("hidden");
    $("#setup-card").classList.remove("hidden");
  });

  $("#error-close").addEventListener("click", () => $("#error-banner").classList.add("hidden"));

  // Right-click custom context menu
  const menu = $("#context-menu");
  document.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    menu.classList.remove("hidden");
    const x = Math.min(e.clientX, window.innerWidth - 160);
    const y = Math.min(e.clientY, window.innerHeight - 130);
    menu.style.left = x + "px";
    menu.style.top = y + "px";
  });
  document.addEventListener("click", () => menu.classList.add("hidden"));
  $("#ctx-refresh").addEventListener("click", () => refreshUsage());
  $("#ctx-hide").addEventListener("click", () => invoke("hide_window"));
  $("#ctx-quit").addEventListener("click", () => invoke("quit"));

  // Follow system theme changes
  window.matchMedia("(prefers-color-scheme: light)").addEventListener("change", () => {
    if (currentTheme === "auto") {
      applyTheme("auto");
    }
  });
}

(async function init() {
  setupEvents();
  try {
    await loadConfig();
  } catch (err) {
    console.error(err);
  }
  // Listen for backend-driven refresh results (e.g. auto refresh timer)
  await listen("usage-updated", (event) => {
    renderUsage(event.payload);
  });
  await listen("usage-error", (event) => {
    showError(String(event.payload));
  });
})();
