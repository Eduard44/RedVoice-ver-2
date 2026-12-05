# Decisions

One short entry per decision: date, choice, why.

- **2026-12-05 — Framework: Tauri.** Small installer (about 10 MB instead of about 100 MB), fast start, and it fits a native speech engine. The old Electron app had large downloads and a fragile installer build.
- **2026-12-05 — Models: OmniVoice first, permissive model researched.** OmniVoice is proven on the owner's PC (about 10 s per line on Vulkan). It is CC-BY-NC, so the app shows the licence before download. A permissive model will be offered too if one runs natively on Vulkan; the user picks.
- **2026-12-05 — No home-made model.** Training a voice model needs huge datasets, expensive compute and specialist work. Out of scope.
- **2026-12-05 — No GPU: fall back to the processor with a warning banner.** Keeps the app usable when a driver breaks.
- **2026-12-05 — Milestone order kept** (setup, Voices, Speak, Script, Subtitles, Resolve export, polish). The Script page is the top feature, but it builds on Voices and Speak.
- **2026-12-05 — Fixing flubbed lines gives a plain WAV.** The owner lines it up in Resolve; no automatic length matching for now.
- **2026-12-05 — Script page: one take per line by default**, more on click. Keeps generation fast.
- **2026-12-05 — Clean reference clips:** read-aloud text while recording, waveform trim, quality check, and import of clean WAVs.
- **2026-12-05 — Character voices:** speed and pitch controls only.
- **2026-12-05 — Look:** dark like Resolve, red accent, left sidebar, simple with an "Advanced" fold, editor-style shortcuts.
- **2026-12-05 — Name RedVoice, simple red logo, MIT licence for the code.** Support link decided later (spot reserved).
- **2026-12-05 — Audience:** owner first, public free download later.
- **2026-12-05 — Updates:** once per milestone. PC helper session only with the owner's OK each time.
- **2026-12-05 — Second model: Qwen3-TTS 1.7B (Apache 2.0)** through qwentts.cpp. It's from the same author as the OmniVoice engine, runs on Vulkan, clones voices and can design new ones. Details in `docs/MODELS.md`.
- **2026-12-05 — Screens are plain HTML, CSS and JavaScript, with no framework and no build step.** There are fewer parts that can break on the build machine (the old app's installer broke inside its UI framework).
- **2026-12-05 — Installed per user, no admin rights.** Data and models live in `%LOCALAPPDATA%\RedVoice`.
- **2026-12-05 — Model files are pinned to an exact revision and checked with SHA-256** after download. Interrupted downloads resume.
