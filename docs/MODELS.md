# Speech models

RedVoice downloads a speech model only after the owner agrees. Every file is pinned to an exact revision and checked with SHA-256.

## In the app

| Model | Files | Size | Licence | Commercial use |
|---|---|---|---|---|
| **OmniVoice** (recommended) | `omnivoice-base-Q8_0.gguf`, `omnivoice-tokenizer-Q8_0.gguf` from [Serveurperso/OmniVoice-GGUF](https://huggingface.co/Serveurperso/OmniVoice-GGUF) | 945 MB | CC BY-NC 4.0 | No |
| **Qwen3-TTS 1.7B** | `qwen-talker-1.7b-base-Q8_0.gguf`, `qwen-tokenizer-12hz-Q8_0.gguf` from [Serveurperso/Qwen3-TTS-GGUF](https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF) | 2.37 GB | Apache 2.0 | Yes |

Models are saved in `%LOCALAPPDATA%\RedVoice\models\<model id>\`.

## Research: a model that allows commercial use (December 2026)

**OmniVoice:** the code is Apache 2.0, but the model weights are CC BY-NC because of the training data (Emilia). This is stated in the [k2-fsa/OmniVoice model card](https://huggingface.co/k2-fsa/OmniVoice). Fine for personal use, not for paid work.

**Qwen3-TTS** (chosen as the second model):
- Weights: Apache 2.0 (Qwen team). Commercial use is allowed.
- Engine: [qwentts.cpp](https://github.com/ServeurpersoCom/qwentts.cpp), MIT. It's from the same author and in the same style as omnivoice.cpp: C++, ggml, Vulkan for Radeon, no Python.
- It clones a voice from a reference clip, and works best with the clip's transcript. RedVoice's read-aloud prompt gives that transcript for free.
- It can also **design new voices** from a description (separate 1.7B "voicedesign" model). That opens the "voice design" idea for later.
- Speed on the RX 9070 XT is not measured yet. It will be measured in milestone 3, next to OmniVoice.

**Other candidates looked at:**
- **Chatterbox** (Resemble AI, MIT): a ggml port exists ([chatterbox.cpp](https://github.com/gianni-cor/chatterbox.cpp), MIT, Vulkan). It's younger and from a different author than the OmniVoice engine. Backup option.
- **Pocket TTS** (Kyutai): weights are CC BY 4.0. Commercial use is allowed with credit. Smaller, likely lower quality.
- **ZONOS3-Mini, VoxCPM2, audio.cpp:** promising, but the Windows/Vulkan builds and licences need more checking. Not chosen for now.

## Engines

The engine programs are built from source on GitHub Actions (Vulkan). That's planned for milestone 3, the first time RedVoice speaks.
