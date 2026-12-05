import { t } from "../strings.js";
import { h } from "../lib.js";

export function render({ go, page, name }) {
  return h(
    "div",
    {},
    h("h1", {}, t("soon.title", { page: name })),
    h("p", { class: "lead" }, t("soon.body", { n: page.milestone })),
    h("button", { class: "btn", onclick: () => go("home") }, t("soon.goHome")),
  );
}
