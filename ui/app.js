import { strings, t } from "./strings.js";
import { call, on, h } from "./lib.js";
import { state, subscribe, refreshModels, refreshGpu, applyProgress, applyFinished } from "./state.js";
import * as home from "./pages/home.js";
import * as settings from "./pages/settings.js";
import * as soon from "./pages/soon.js";

// Pages in sidebar order. `milestone` marks pages that aren't built yet.
const pages = [
  { id: "home", view: home },
  { id: "voices", view: soon, milestone: 2 },
  { id: "speak", view: soon, milestone: 3 },
  { id: "script", view: soon, milestone: 4 },
  { id: "subtitles", view: soon, milestone: 5 },
  { id: "settings", view: settings },
];

let current = "home";

function go(id) {
  current = id;
  renderNav();
  rerender();
  document.querySelector("main").scrollTop = 0;
}

function renderNav() {
  const nav = document.getElementById("nav");
  nav.replaceChildren(
    ...pages.map((p) =>
      h(
        "li",
        {},
        h(
          "button",
          { "aria-current": p.id === current ? "page" : null, onclick: () => go(p.id) },
          strings.nav[p.id],
          p.milestone ? h("span", { class: "soon" }, "soon") : null,
        ),
      ),
    ),
  );
}

function renderPage() {
  const root = document.getElementById("page");
  const page = pages.find((p) => p.id === current);
  root.replaceChildren(page.view.render({ go, page, name: strings.nav[page.id] }));
}

function renderBanners() {
  const el = document.getElementById("banners");
  const list = [];
  if (state.gpu && state.gpu.mode === "cpu") {
    list.push(h("div", { class: "banner warn" }, t("cpuBanner")));
  }
  if (state.models && !state.models.some((m) => m.installed) && current !== "home") {
    list.push(
      h(
        "div",
        { class: "banner info" },
        t("noModelBanner"),
        h("button", { class: "link", onclick: () => go("home") }, t("noModelAction")),
      ),
    );
  }
  el.replaceChildren(...list);
}

function rerender() {
  renderBanners();
  renderPage();
}

// Ctrl+1 … Ctrl+6 switch pages.
document.addEventListener("keydown", (e) => {
  if (e.ctrlKey && !e.altKey && !e.shiftKey && /^[1-9]$/.test(e.key)) {
    const p = pages[Number(e.key) - 1];
    if (p) {
      e.preventDefault();
      go(p.id);
    }
  }
});

async function start() {
  document.getElementById("brand-name").textContent = strings.appName;
  const info = await call("app_info");
  state.info = info;
  document.getElementById("version").textContent = `v${info.version}`;
  subscribe(rerender);
  renderNav();
  rerender();
  await on("download-progress", applyProgress);
  await on("download-finished", applyFinished);
  await Promise.all([refreshGpu(false), refreshModels()]);
}

start().catch((err) => {
  document.getElementById("page").replaceChildren(h("p", { class: "error" }, t("errors.generic", { msg: err })));
});
