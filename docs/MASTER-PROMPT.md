# RedVoice: master prompt (v1)

Read this file first, before any work in this repository. It is the plan and the working rules.

## Who it's for

The owner is a video editor, not a programmer. Explain everything in plain, short words. Show the result, not the code. When the owner needs to do something on the PC, give numbered steps, one action each.

## What RedVoice is

A free, offline voice-cloning app for Windows, written from scratch. It is the owner's own app: **no code is copied from VoiceStudio, OmniVoice Studio or any other app.** An earlier version was a fork of VoiceStudio. That fork shows which features the owner liked, but none of its code is reused here. Third-party libraries and models are fine when their licences allow it; list each one in `docs/THIRD-PARTY.md`.

### Target PC

- Windows 11, x64
- AMD Radeon RX 9070 XT (RDNA 4), Ryzen 7 7800X3D
- Must also work without a Radeon card (processor fallback), just slower

### Main ideas

1. **No Python.** The speech engine is a native program (a GGUF model run with ggml/llama.cpp-style code and Vulkan for Radeon). The installer stays small.
2. **Model download only with consent.** The app asks before it downloads the speech model (about 1 GB). It shows the size, where the model comes from and its licence. With "No" the app still opens and explains what's missing.
3. **Offline after setup.** Once the model is downloaded, nothing goes online. No accounts, no analytics, no update checks unless the owner turns them on later.
4. **Built on GitHub.** The owner does not install programming tools. All code is written here, GitHub Actions builds the Windows installer, and the owner installs and tests it on the PC.
5. **Resolve via a timeline file.** No Resolve scripting (it needs Python). RedVoice exports a timeline file (FCPXML, or OTIO if that works better) plus the WAV files. The owner imports it with **File › Import › Timeline** in DaVinci Resolve.

### Model licence warning

The OmniVoice model the fork used is **CC-BY-NC** (personal, non-commercial use only). That's fine while RedVoice is free and personal, but the app must show that licence before downloading. Check whether a permissive model (for example Chatterbox, said to be MIT: verify) can run as GGUF on Vulkan. If so, offer it as well.

What we already know from the fork on the owner's PC: OmniVoice GGUF, Q8_0, on Vulkan with the RX 9070 XT made a cloned line in about 10 seconds (about 98 seconds on the processor). The voice resemblance was very good. A clean reference clip matters: the model copies stumbles and "uhh"s too.

## Look and feel

- Dark theme, RedVoice red accent, simple layout for editors.
- English only at first. Keep every text string in one place so translations can come later.
- Big, clear buttons. Plain error messages that say what to do next.

## Framework

Not decided yet. Choose at the start of milestone 1 and write down why in `docs/DECISIONS.md`.

- **Tauri** (Rust and a web UI): small installer and fast.
- **Electron**: bigger installer but a familiar toolchain.

Lean towards Tauri, because the engine is native and a small installer is a goal. Tell the owner the choice in one plain sentence.

## Milestones

Each milestone ends with a test the owner does on the PC. Don't start the next milestone until the owner says the test passed. A milestone is done only when GitHub builds an installer the owner can download and the test steps are written in `docs/TESTS.md`.

| # | Milestone | Owner test |
|---|---|---|
| 0 | Repository, README, this master prompt | Owner sees the repo on GitHub |
| 1 | App window in RedVoice style. Check for a Radeon card and Vulkan support. Model download with consent (size, source, licence, progress, can cancel) | Install, open, see the GPU check, download the model |
| 2 | **Voices.** Record from the microphone or import a clip, trim it, name it, save it. List, play and delete voices | Make a voice from a 10–20 s clip |
| 3 | **Speak.** Type text, choose a voice, generate a take, play it, save it as WAV. Show the generation time and whether the GPU or processor was used | Generate a line on the GPU in roughly 10 s |
| 4 | **Script page.** A list of lines. Each line can have several takes; choose the best one. Export all chosen takes as 48 kHz 24-bit WAV | Write a 5-line script and export it |
| 5 | **Subtitles.** Import an SRT. Each subtitle becomes a line. Fit each take to its time slot (warn when it's too long, offer a speed-up within limits) | Import an SRT and generate all the lines |
| 6 | **Resolve export.** A timeline file with every take at its time, plus an SRT. Imports cleanly into DaVinci Resolve | Import the timeline into Resolve; clips land in the right places |
| 7 | **Installer polish.** Built automatically on GitHub, version number, uninstall keeps voices unless asked, optional public download on the Releases page | Install over an older version; voices and projects stay |

Later ideas, not now: voice design (needs a model that supports it), more languages, a support/donate link, a licence for the code.

## Working rules

- **No mentions of AI tools or assistants anywhere in the repository or on GitHub.** This covers commits, pull requests, comments, file names and docs. No "Co-authored-by" lines for tools and no "generated with" lines.
- Commits use the owner's git identity only.
- Work on a branch, open a pull request, check that the build passes, then merge it. The owner has approved merging without asking each time.
- Keep pull requests small, one topic each, with a short plain description.
- Never add network calls beyond the consented model download.
- Explain test steps for the owner in plain language: what to click, and what they should see.
- When something fails on the PC, ask for a screenshot or the log file. Say exactly where the log file is.
- Record decisions in `docs/DECISIONS.md` (one short entry each: date, choice, why).
