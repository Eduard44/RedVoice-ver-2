import { strings, t } from "../strings.js";
import { call, h, toast } from "../lib.js";
import { state } from "../state.js";

export function render() {
  const info = state.info ?? {};
  const open = (which) => call("open_folder", { which }).catch(() => toast(t("errors.openFailed")));
  const row = (label, path, which) =>
    h(
      "div",
      {},
      h("div", {}, h("div", {}, label), h("div", { class: "path selectable" }, path)),
      h("button", { class: "btn", onclick: () => open(which) }, t("settings.open")),
    );

  return h(
    "div",
    {},
    h("h1", {}, t("settings.title")),
    h("p", { class: "lead" }, t("settings.version", { version: info.version ?? "" })),
    h(
      "section",
      { class: "card" },
      h("h2", {}, t("settings.folders")),
      h(
        "div",
        { class: "rows" },
        row(t("settings.dataFolder"), info.dataDir, "data"),
        row(t("settings.modelsFolder"), info.modelsDir, "models"),
        row(t("settings.logFile"), info.logFile, "logs"),
      ),
      h("p", { class: "muted small", style: { marginBottom: 0 } }, t("settings.logHelp")),
    ),
    h(
      "section",
      { class: "card" },
      h("h2", {}, t("settings.shortcuts")),
      h(
        "div",
        { class: "rows" },
        strings.settings.shortcutList.map(([keys, what]) => h("div", {}, h("span", {}, what), h("kbd", {}, keys))),
      ),
    ),
    h(
      "section",
      { class: "card" },
      h("h2", {}, t("settings.privacy")),
      h("p", { style: { margin: 0 } }, t("settings.privacyText")),
    ),
  );
}
