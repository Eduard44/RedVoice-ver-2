# RedVoice: master prompt (v2)

Read this file first, before any work in this repository. It is the plan and the working rules. Decisions and their reasons are in `docs/DECISIONS.md`.

## Who it's for

The owner is a video editor (DaVinci Resolve), not a programmer. Explain everything in plain, short words. Show the result, not the code. When the owner needs to do something on the PC, give numbered steps, one action each.

RedVoice is built for the owner first. Later it gets a public free download, with an optional "support me" button.

## How the owner works

- Makes **YouTube and social videos**, in **English**. Scripts are usually **short (under 20 lines)**.
- Clones **their own voice** and **character voices**.
- Uses the cloned voice for four jobs:
  1. **Full voice-over** from a written script
  2. **Fixing flubbed lines.** Type the right words and get a new WAV, which the owner lines up in Resolve by hand (no automatic length matching)
  3. **Dubbing from subtitles** (SRT), timed to the video
  4. **Temporary voice-over** while editing
- What slows the owner down today: recording sessions (mic setup, retakes, own stumbles), re-recording a whole take for one wrong word, timing lines to the picture, and keeping track of many takes.

## What RedVoice is

A free, offline voice-cloning app for Windows, written from scratch. **No code is copied from VoiceStudio, OmniVoice Studio, the old RedVoice fork or any other app.** The old fork may be read only to understand which features the owner liked. Third-party libraries and models are fine when their licences allow it; list each one in `docs/THIRD-PARTY.md`.

### Target PC

- Windows 11, x64
- AMD Radeon RX 9070 XT (RDNA 4), Ryzen 7 7800X3D
- Without a working Radeon/Vulkan setup: **use the processor and show a clear warning banner** (about 100 s per line instead of about 10 s)

### Main ideas

1. **No Python.** The speech engine is a native program (GGUF model, ggml, Vulkan for Radeon). Small installer.
2. **Model download only with consent.** The app shows size, source and **licence** before it downloads. With "No" the app still opens and explains what's missing.
3. **Offline after setup.** No accounts, no analytics, no update checks unless the owner turns them on later.
4. **Built on GitHub.** The owner installs no programming tools. GitHub Actions builds the Windows installer.
5. **Resolve via a timeline file** (FCPXML or OTIO) plus WAVs, imported with **File › Import › Timeline**.

### Models

- **OmniVoice** (GGUF, Q8_0, Vulkan) first. Proven on the owner's PC: about 10 s per line on the GPU, excellent resemblance. Licence **CC-BY-NC** (non-commercial).
- **Also find a permissive model** (allows commercial use, e.g. Chatterbox: verify the licence) that runs natively on Vulkan without Python. If one works well, offer it as a second choice. The user picks the model, and the app shows each licence clearly.
- Making our own model is out of scope (far too much data, compute and cost).
- The GGUF OmniVoice engine can clone voices but not design new ones.

## Look and feel

- **Dark, like DaVinci Resolve**: dark grey panels, RedVoice red accent.
- **Left sidebar** with pages (Voices, Speak, Script, Subtitles, Settings), one page at a time.
- **Simple by default**, extra controls under an **"Advanced"** fold.
- **Editor-style keyboard shortcuts** (Space plays, J/K/L-style keys, quick keys for takes, arrows move between lines). List them on a help sheet in the app.
- English only at first. All text strings in one place so translations can come later.
- Big, clear buttons. Plain error messages that say what to do next.
- Logo: a simple red mark (a sound wave in a rounded square), made for the app and the installer. The owner may replace it later.

## Framework

**Tauri** (Rust and a web UI): small installer, fast start, a good fit for the native engine. See `docs/DECISIONS.md`.

## Milestones

Each milestone ends with a test the owner does on the PC. Don't start the next milestone until the owner says the test passed. A milestone is done only when GitHub builds an installer the owner can download and the test steps are in `docs/TESTS.md`.

| # | Milestone | Owner test |
|---|---|---|
| 0 | Repository, README, this master prompt | Owner sees the repo on GitHub |
| 1 | App window in RedVoice style (sidebar, dark theme, logo). Check for a Radeon card and Vulkan; fall back to the processor with a banner. Model download with consent (size, source, licence, progress, cancel). Research the permissive model and write down the result | Install, open, see the GPU check, download the model |
| 2 | **Voices.** Record from the mic with an on-screen **read-aloud text**, or import a clip. **Waveform trim and cut.** **Quality check** (noise, clipping, too quiet, too short or too long). Name and save. List, play, delete | Make a clean voice from a 10–20 s clip |
| 3 | **Speak.** Type text, choose a voice, generate, play, save as WAV (also the "fix a flubbed line" tool). **Speed and pitch** controls (under Advanced). Show the generation time and GPU or processor | Generate a line on the GPU in about 10 s |
| 4 | **Script page** (the owner's top feature). List of lines. **One take per line by default; "another take" on click.** Pick the best take. Keyboard shortcuts. Export the chosen takes as 48 kHz 24-bit WAV | Write a 5-line script and export it |
| 5 | **Subtitles.** Import an SRT; each subtitle becomes a line. Fit each take to its time slot (warn when it's too long, offer a speed-up within limits) | Import an SRT and generate all the lines |
| 6 | **Resolve export.** Timeline file with every take at its time, plus an SRT | Import into Resolve; clips land in the right places |
| 7 | **Installer polish.** Version number, uninstall keeps voices unless asked, optional public download on Releases, "Support me" button (link added once the owner has an account), second model if research found one | Install over an older version; voices and projects stay |

Later ideas, not now: voice design (needs a model that supports it), more languages, automatic length matching for fixes.

## Working rules

- **No mentions of AI tools or assistants anywhere in the repository or on GitHub**: commits, pull requests, comments, file names, docs. No "Co-authored-by" or "generated with" lines.
- Commit only with the owner's git identity (name: Grizley). Check `git log` before pushing. Don't put the owner's email or personal details in files.
- Work on a branch, open a pull request, check that the build passes, then merge. The owner approved merging without asking each time. Remove any tool footer from PR text right after creating it. Never post GitHub comments.
- Keep pull requests small, one topic each, with a short plain description.
- Never add network calls beyond the consented model download.
- **Updates to the owner: one message per milestone**, when an installer is ready, with numbered test steps.
- The owner's PC helper session ("RedVoice test session") may be used to download and run installers or collect logs, but **ask the owner each time**.
- When something fails on the PC, ask for a screenshot or the log file, and say exactly where the log file is.
- Record decisions in `docs/DECISIONS.md` (date, choice, why).
- Code licence: **MIT**.
