// Every text the app shows lives here, so it can be translated later.
// {name} placeholders are filled in by t().

export const strings = {
  appName: "RedVoice",

  nav: {
    home: "Home",
    voices: "Voices",
    speak: "Speak",
    script: "Script",
    subtitles: "Subtitles",
    settings: "Settings",
  },

  soon: {
    title: "{page} is coming soon",
    body: "This page arrives in milestone {n}. For now, set up your graphics card and speech model on the Home page.",
    goHome: "Go to Home",
  },

  home: {
    title: "Welcome to RedVoice",
    intro: "Two quick checks before you start: your graphics card, and a speech model.",
  },

  gpu: {
    title: "Graphics card",
    checking: "Checking your graphics card…",
    usingGpu: "Using {name}",
    gpuDetail: "{vram} of video memory · Vulkan {vulkan}",
    usingCpu: "Using the processor ({cpu})",
    cpuDetail: "This works, but each line takes about 10 times longer (around 1–2 minutes instead of about 10 seconds).",
    reason: {
      noVulkan: "Your graphics driver doesn't offer Vulkan, or it didn't answer.",
      noDevices: "No graphics card was found through Vulkan.",
      noGoodDevice: "No dedicated graphics card with at least 3 GB of video memory was found.",
    },
    fix: "To fix it: install the latest AMD Software: Adrenalin Edition driver from amd.com, restart the PC, then click “Check again”.",
    again: "Check again",
    allDevices: "All devices found",
    noneFound: "None",
    kind: {
      dedicated: "dedicated card",
      integrated: "built into the processor",
      software: "software",
      virtual: "virtual",
      other: "other",
    },
  },

  cpuBanner: "RedVoice is using the processor, so lines will be slow. Open Home for details.",
  noModelBanner: "No speech model yet. Download one on the Home page to start making voices.",
  noModelAction: "Go to Home",

  models: {
    title: "Speech model",
    intro: "The speech model is the part that turns text into a voice. Download it once; after that RedVoice works offline.",
    recommended: "Recommended",
    omnivoiceBlurb: "Excellent likeness to the voice you clone. About 10 seconds per line on your graphics card.",
    qwenBlurb: "Free for any use, including paid work. Can also design new voices later. Speed on your PC is not tested yet.",
    size: "Size",
    licence: "Licence",
    source: "From",
    nonCommercial: "Personal use only",
    commercialOk: "Commercial use OK",
    download: "Download…",
    resume: "Resume download…",
    ready: "Ready",
    delete: "Delete",
    deleteConfirm: "Delete {name} from this PC? You can download it again later.",
    cancel: "Cancel",
    downloading: "Downloading {file}",
    verifying: "Checking {file}",
    progress: "{done} of {total}",
    speed: "{speed}/s · about {left} left",
    error: {
      cancelled: "Download stopped. Click “Resume download…” to continue where it left off.",
      network: "The download was interrupted. Check your internet connection, then click “Resume download…”.",
      noSpace: "Not enough free space on the disk. Free up {size} or more, then try again.",
      checksum: "The downloaded file was damaged, so it was removed. Please download again.",
      disk: "RedVoice couldn't write the file to disk. Check that the disk isn't full or read-only, then try again.",
      busy: "Another download is already running.",
      unknownModel: "That model isn't known.",
    },
  },

  consent: {
    title: "Download {name}?",
    lead: "RedVoice will download the speech model from the internet. Nothing else is sent or received.",
    size: "Download size",
    source: "Comes from",
    licence: "Licence",
    folder: "Saved to",
    ncNote: "This licence allows personal, non-commercial use only. Don't use voices made with it in paid or monetised work.",
    okNote: "This licence allows any use, including commercial work.",
    readLicence: "Read the licence",
    yes: "Download",
    no: "Not now",
  },

  settings: {
    title: "Settings",
    about: "About",
    version: "Version {version}",
    folders: "Folders",
    dataFolder: "RedVoice folder",
    modelsFolder: "Speech models",
    logFile: "Log file",
    open: "Open",
    logHelp: "If something goes wrong, send this log file along with a screenshot.",
    shortcuts: "Keyboard shortcuts",
    shortcutList: [
      ["Ctrl + 1 … 6", "Switch pages"],
    ],
    privacy: "Privacy",
    privacyText: "RedVoice has no account, no analytics and no update checks. It only goes online when you click Download for a speech model.",
  },

  errors: {
    generic: "Something went wrong: {msg}",
    openFailed: "Windows couldn't open that.",
  },
};

/** Look up a string by dotted key, e.g. t("models.ready"), and fill {placeholders}. */
export function t(key, vars = {}) {
  const value = key.split(".").reduce((o, k) => (o == null ? o : o[k]), strings);
  if (typeof value !== "string") return key;
  return value.replace(/\{(\w+)\}/g, (_, k) => (k in vars ? String(vars[k]) : `{${k}}`));
}
