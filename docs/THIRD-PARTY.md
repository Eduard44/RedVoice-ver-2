# Third-party software and models

## Built into the app

| Name | What it does | Licence |
|---|---|---|
| [Tauri](https://tauri.app) | App window and installer | MIT / Apache 2.0 |
| [ash](https://github.com/ash-rs/ash) | Talks to Vulkan for the graphics card check | MIT / Apache 2.0 |
| [reqwest](https://github.com/seanmonstar/reqwest) with rustls | Model download | MIT / Apache 2.0 |
| [sha2](https://github.com/RustCrypto/hashes), [hex](https://github.com/KokaKiwi/rust-hex) | File checks after download | MIT / Apache 2.0 |
| [fs2](https://github.com/danburkert/fs2-rs) | Free disk space check | MIT / Apache 2.0 |
| [raw-cpuid](https://github.com/gz/rust-cpuid) | Processor name | MIT |
| [serde](https://serde.rs) | Data exchange between the window and the app | MIT / Apache 2.0 |

Smaller libraries pulled in by these are listed in `src-tauri/Cargo.lock`.

## Downloaded only with the owner's consent

| Model | Licence |
|---|---|
| OmniVoice GGUF (Serveurperso/OmniVoice-GGUF, from k2-fsa/OmniVoice) | CC BY-NC 4.0 |
| Qwen3-TTS GGUF (Serveurperso/Qwen3-TTS-GGUF, from Qwen/Qwen3-TTS) | Apache 2.0 |
