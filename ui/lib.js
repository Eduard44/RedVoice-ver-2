// Small helpers shared by all pages.

const tauri = window.__TAURI__;

/** Call a Rust command. */
export function call(cmd, args = {}) {
  return tauri.core.invoke(cmd, args);
}

/** Listen to an event sent from Rust. */
export function on(event, fn) {
  return tauri.event.listen(event, (e) => fn(e.payload));
}

/**
 * Build an element: h("button", { class: "btn", onclick }, "Text", child...).
 * Text is always inserted as text, never as HTML.
 */
export function h(tag, attrs = {}, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v == null || v === false) continue;
    if (k.startsWith("on") && typeof v === "function") el.addEventListener(k.slice(2), v);
    else if (k === "class") el.className = v;
    else if (k === "style" && typeof v === "object") Object.assign(el.style, v);
    else el.setAttribute(k, v === true ? "" : v);
  }
  for (const c of children.flat()) {
    if (c == null || c === false) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return el;
}

/** 945284608 -> "945 MB", 2370598880 -> "2.37 GB" (decimal, like Windows Explorer's download sizes). */
export function bytes(n) {
  if (n >= 1e9) return `${(n / 1e9).toFixed(2)} GB`;
  if (n >= 1e6) return `${Math.round(n / 1e6)} MB`;
  if (n >= 1e3) return `${Math.round(n / 1e3)} KB`;
  return `${n} B`;
}

/** Seconds -> "3 min", "45 s", "1 h 5 min". */
export function duration(s) {
  if (!isFinite(s) || s < 0) return "…";
  s = Math.round(s);
  if (s < 60) return `${s} s`;
  const m = Math.round(s / 60);
  if (m < 60) return `${m} min`;
  return `${Math.floor(m / 60)} h ${m % 60} min`;
}

let toastTimer;
export function toast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.remove("show"), 3500);
}
