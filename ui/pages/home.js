import { strings, t } from "../strings.js";
import { call, h, bytes, duration, toast } from "../lib.js";
import { state, refreshGpu, refreshModels, notify } from "../state.js";

// Remember whether "All devices found" is open, since the page re-renders often.
let devicesOpen = false;

export function render() {
  return h(
    "div",
    {},
    h("h1", {}, t("home.title")),
    h("p", { class: "lead" }, t("home.intro")),
    gpuCard(),
    modelsCard(),
  );
}

function gpuCard() {
  const g = state.gpu;
  let status;
  if (!g || state.gpuChecking) {
    status = h("div", { class: "status" }, h("span", { class: "dot busy" }), h("div", {}, h("strong", {}, t("gpu.checking"))));
  } else if (g.mode === "gpu") {
    const c = g.chosen;
    status = h(
      "div",
      { class: "status" },
      h("span", { class: "dot ok" }),
      h(
        "div",
        {},
        h("strong", {}, t("gpu.usingGpu", { name: c.name })),
        h("span", { class: "muted" }, t("gpu.gpuDetail", { vram: gb(c.vramMb), vulkan: c.vulkanVersion })),
      ),
    );
  } else {
    status = h(
      "div",
      { class: "status" },
      h("span", { class: "dot warn" }),
      h(
        "div",
        {},
        h("strong", {}, t("gpu.usingCpu", { cpu: g.cpuName })),
        h("p", { class: "muted", style: { margin: "4px 0" } }, t(`gpu.reason.${g.reason}`)),
        h("p", { class: "muted", style: { margin: "4px 0" } }, t("gpu.cpuDetail")),
        h("p", { style: { margin: "8px 0 0" } }, t("gpu.fix")),
      ),
    );
  }

  const devices = g?.devices ?? [];
  const details = h(
    "details",
    { open: devicesOpen, ontoggle: (e) => (devicesOpen = e.target.open) },
    h("summary", {}, t("gpu.allDevices")),
    devices.length
      ? h(
          "ul",
          {},
          devices.map((d) =>
            h("li", { class: "selectable" }, `${d.name} — ${strings.gpu.kind[d.kind] ?? d.kind}, ${gb(d.vramMb)}, Vulkan ${d.vulkanVersion}`),
          ),
        )
      : h("ul", {}, h("li", {}, t("gpu.noneFound"))),
    g?.detail ? h("p", { class: "small muted selectable" }, g.detail) : null,
  );

  return h(
    "section",
    { class: "card" },
    h(
      "div",
      { class: "card-head" },
      h("h2", {}, t("gpu.title")),
      h("button", { class: "btn", disabled: state.gpuChecking, onclick: () => refreshGpu(true) }, t("gpu.again")),
    ),
    status,
    details,
  );
}

function gb(mb) {
  return mb >= 1024 ? `${Math.round(mb / 1024)} GB` : `${mb} MB`;
}

function modelsCard() {
  const list = state.models ?? [];
  return h(
    "section",
    { class: "card" },
    h("h2", {}, t("models.title")),
    h("p", { class: "muted", style: { margin: 0 } }, t("models.intro")),
    list.map(modelBox),
  );
}

function modelBox(m) {
  const p = state.progress[m.id];
  const err = state.errors[m.id];
  const anyDownloading = state.models.some((x) => x.downloading) || Object.keys(state.progress).length > 0;
  const busy = m.downloading || !!p;

  let actions;
  if (m.installed) {
    actions = [
      h("span", { class: "ready" }, "✓ ", t("models.ready")),
      h("button", { class: "btn danger", onclick: () => remove(m) }, t("models.delete")),
    ];
  } else if (busy) {
    actions = [h("button", { class: "btn", onclick: () => call("model_cancel") }, t("models.cancel"))];
  } else {
    actions = [
      h(
        "button",
        { class: "btn primary", disabled: anyDownloading, onclick: () => askConsent(m) },
        m.onDisk > 0 ? t("models.resume") : t("models.download"),
      ),
    ];
  }

  return h(
    "div",
    { class: "model" },
    h(
      "div",
      { class: "model-top" },
      h(
        "div",
        {},
        h(
          "h3",
          {},
          m.name,
          m.recommended ? h("span", { class: "tag red" }, t("models.recommended")) : null,
          h("span", { class: m.commercialOk ? "tag ok" : "tag nc" }, m.commercialOk ? t("models.commercialOk") : t("models.nonCommercial")),
        ),
        h("div", { class: "muted small" }, t(`models.${m.blurb}`)),
      ),
      h("div", { class: "actions" }, actions),
    ),
    h(
      "dl",
      { class: "facts" },
      h("dt", {}, t("models.size")),
      h("dd", {}, bytes(m.totalSize)),
      h("dt", {}, t("models.licence")),
      h("dd", {}, h("button", { class: "link", onclick: () => openLink(m.licenceUrl) }, m.licence)),
      h("dt", {}, t("models.source")),
      h("dd", {}, h("button", { class: "link", onclick: () => openLink(m.sourceUrl) }, m.sourceRepo)),
    ),
    p ? progressView(p) : null,
    err && !busy ? h("p", { class: "error" }, t(`models.error.${err.error}`, { size: bytes(m.totalSize - m.onDisk) })) : null,
  );
}

function progressView(p) {
  const pct = p.total ? (p.done / p.total) * 100 : 0;
  const verifying = p.stage === "verifying";
  const left = p.bytesPerSec > 0 ? (p.total - p.done) / p.bytesPerSec : NaN;
  return h(
    "div",
    {},
    h("div", { class: verifying ? "bar verify" : "bar" }, h("div", { style: { width: `${pct.toFixed(1)}%` } })),
    h(
      "div",
      { class: "progress-row" },
      h("span", {}, t(verifying ? "models.verifying" : "models.downloading", { file: p.file })),
      h(
        "span",
        {},
        t("models.progress", { done: bytes(p.done), total: bytes(p.total) }),
        !verifying && p.bytesPerSec > 0 ? ` · ${t("models.speed", { speed: bytes(p.bytesPerSec), left: duration(left) })}` : "",
      ),
    ),
  );
}

function askConsent(m) {
  const dlg = document.getElementById("dialog");
  const close = () => dlg.close();
  const yes = async () => {
    dlg.close();
    delete state.errors[m.id];
    state.progress[m.id] = { id: m.id, stage: "downloading", file: m.files[0].name, done: m.onDisk, total: m.totalSize, bytesPerSec: 0 };
    notify();
    try {
      await call("model_download", { id: m.id });
    } catch (e) {
      delete state.progress[m.id];
      state.errors[m.id] = { error: String(e) };
      notify();
    }
    refreshModels();
  };
  dlg.replaceChildren(
    h("h2", {}, t("consent.title", { name: m.name })),
    h("p", { class: "muted" }, t("consent.lead")),
    h(
      "dl",
      { class: "facts" },
      h("dt", {}, t("consent.size")),
      h("dd", {}, bytes(m.totalSize)),
      h("dt", {}, t("consent.source")),
      h("dd", { class: "selectable" }, m.sourceUrl),
      h("dt", {}, t("consent.licence")),
      h("dd", {}, m.licence, " · ", h("button", { class: "link", onclick: () => openLink(m.licenceUrl) }, t("consent.readLicence"))),
      h("dt", {}, t("consent.folder")),
      h("dd", { class: "selectable path" }, state.info?.modelsDir ?? ""),
    ),
    h("p", { class: m.commercialOk ? "note ok" : "note nc" }, m.commercialOk ? t("consent.okNote") : t("consent.ncNote")),
    h(
      "div",
      { class: "dialog-actions" },
      h("button", { class: "btn", onclick: close }, t("consent.no")),
      h("button", { class: "btn primary", onclick: yes, autofocus: true }, t("consent.yes")),
    ),
  );
  dlg.showModal();
}

function remove(m) {
  const dlg = document.getElementById("dialog");
  dlg.replaceChildren(
    h("p", {}, t("models.deleteConfirm", { name: m.name })),
    h(
      "div",
      { class: "dialog-actions" },
      h("button", { class: "btn", onclick: () => dlg.close(), autofocus: true }, t("consent.no")),
      h(
        "button",
        {
          class: "btn primary",
          onclick: async () => {
            dlg.close();
            try {
              await call("model_delete", { id: m.id });
            } catch (e) {
              toast(t(`models.error.${e}`));
            }
            refreshModels();
          },
        },
        t("models.delete"),
      ),
    ),
  );
  dlg.showModal();
}

function openLink(url) {
  call("open_link", { url }).catch(() => toast(t("errors.openFailed")));
}
