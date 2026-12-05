// App state shared by pages. Pages read `state`; changes call `notify()`,
// which re-renders the current page.

import { call } from "./lib.js";

export const state = {
  info: null,
  gpu: null,
  gpuChecking: false,
  models: null,
  /** Live download progress keyed by model id. */
  progress: {},
  /** Last download error keyed by model id: { error, detail }. */
  errors: {},
};

const listeners = new Set();
export function subscribe(fn) {
  listeners.add(fn);
}

let scheduled = false;
export function notify() {
  if (scheduled) return;
  scheduled = true;
  requestAnimationFrame(() => {
    scheduled = false;
    listeners.forEach((fn) => fn());
  });
}

export async function refreshGpu(again) {
  state.gpuChecking = true;
  notify();
  try {
    state.gpu = await call("gpu_check", { again });
  } finally {
    state.gpuChecking = false;
    notify();
  }
}

export async function refreshModels() {
  state.models = await call("model_list");
  notify();
}

export function applyProgress(p) {
  state.progress[p.id] = p;
  notify();
}

export async function applyFinished(f) {
  delete state.progress[f.id];
  if (f.ok) delete state.errors[f.id];
  else state.errors[f.id] = { error: f.error, detail: f.detail };
  await refreshModels();
}
