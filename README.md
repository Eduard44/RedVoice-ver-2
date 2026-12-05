# RedVoice

A free, offline voice-cloning app for Windows, made for video editors.

Record or import a short clip of a voice, type a line, and RedVoice speaks it in that voice. You can write a script line by line, pick the best take for each line, and send the result to DaVinci Resolve as a timeline file.

- Runs on your own PC. Once the speech model is downloaded, nothing goes online.
- Uses AMD Radeon graphics cards through Vulkan, and falls back to the processor when there is no supported card.
- Free. A "support the project" link may come later.

## Status

Milestone 1: the app window, a graphics card check and the speech model download. The plan and milestones are in [docs/MASTER-PROMPT.md](docs/MASTER-PROMPT.md). Test steps are in [docs/TESTS.md](docs/TESTS.md).

## Download

Windows installers are built automatically. Open the **Actions** tab, pick the newest green **Build Windows installer** run, and download **RedVoice-installer** under Artifacts.

## Licence

The RedVoice code is under the [MIT licence](LICENSE). The speech models have their own licences, which the app shows before it downloads anything (see [docs/MODELS.md](docs/MODELS.md)). OmniVoice is for non-commercial use only; Qwen3-TTS allows commercial use.
