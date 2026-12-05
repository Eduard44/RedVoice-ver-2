//! The speech models RedVoice can download. Each file is pinned to an exact
//! revision and checked against its SHA-256 after download.

use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ModelFile {
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    /// Key into the UI strings for the short description.
    pub blurb: &'static str,
    pub licence: &'static str,
    pub licence_url: &'static str,
    /// True when the licence allows commercial use.
    pub commercial_ok: bool,
    pub source_repo: &'static str,
    pub source_url: &'static str,
    pub revision: &'static str,
    pub files: Vec<ModelFile>,
    pub recommended: bool,
}

impl Model {
    pub fn total_size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }

    pub fn file_url(&self, file: &ModelFile) -> String {
        format!(
            "https://huggingface.co/{}/resolve/{}/{}",
            self.source_repo, self.revision, file.name
        )
    }

    pub fn dir(&self, models_root: &Path) -> PathBuf {
        models_root.join(self.id)
    }
}

pub fn catalog() -> Vec<Model> {
    vec![
        Model {
            id: "omnivoice-q8",
            name: "OmniVoice",
            blurb: "omnivoiceBlurb",
            licence: "CC BY-NC 4.0 (non-commercial)",
            licence_url: "https://creativecommons.org/licenses/by-nc/4.0/",
            commercial_ok: false,
            source_repo: "Serveurperso/OmniVoice-GGUF",
            source_url: "https://huggingface.co/Serveurperso/OmniVoice-GGUF",
            revision: "017094167b5c9ed565a5076ac9b3b93c5ecf5c73",
            files: vec![
                ModelFile {
                    name: "omnivoice-base-Q8_0.gguf",
                    size: 656_395_008,
                    sha256: "2882d887921798aea13d45236556bdf8012842ab6f8cd2690943eead6289f298",
                },
                ModelFile {
                    name: "omnivoice-tokenizer-Q8_0.gguf",
                    size: 288_889_600,
                    sha256: "75204fa566a8e30984e7a1066da6557184c9fd099c8f1bc0cb5b9415edfec255",
                },
            ],
            recommended: true,
        },
        Model {
            id: "qwen3tts-1.7b-q8",
            name: "Qwen3-TTS",
            blurb: "qwenBlurb",
            licence: "Apache 2.0 (commercial use allowed)",
            licence_url: "https://www.apache.org/licenses/LICENSE-2.0",
            commercial_ok: true,
            source_repo: "Serveurperso/Qwen3-TTS-GGUF",
            source_url: "https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF",
            revision: "b7ee2e8c7459c3bea99da23e3d178125a7d1713c",
            files: vec![
                ModelFile {
                    name: "qwen-talker-1.7b-base-Q8_0.gguf",
                    size: 2_079_448_256,
                    sha256: "4b9a33a236908dd9435a42f7a396e38038329d053b704342a6413c08544c4fda",
                },
                ModelFile {
                    name: "qwen-tokenizer-12hz-Q8_0.gguf",
                    size: 291_150_624,
                    sha256: "1883beeed99348fc35e23dd225e9082f93f6f8c109330a33d935baa8acdbfd94",
                },
            ],
            recommended: false,
        },
    ]
}

pub fn find(id: &str) -> Option<Model> {
    catalog().into_iter().find(|m| m.id == id)
}

/// A file counts as installed when it exists with the right size and a
/// `.ok` marker written after its checksum matched.
pub fn file_installed(dir: &Path, file: &ModelFile) -> bool {
    let path = dir.join(file.name);
    let size_ok = std::fs::metadata(&path).map(|m| m.len() == file.size).unwrap_or(false);
    size_ok && marker_path(dir, file).exists()
}

pub fn marker_path(dir: &Path, file: &ModelFile) -> PathBuf {
    dir.join(format!("{}.ok", file.name))
}

pub fn part_path(dir: &Path, file: &ModelFile) -> PathBuf {
    dir.join(format!("{}.part", file.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_sane() {
        let cat = catalog();
        assert_eq!(cat.iter().filter(|m| m.recommended).count(), 1);
        for m in &cat {
            assert!(!m.files.is_empty());
            for f in &m.files {
                assert_eq!(f.sha256.len(), 64);
                assert!(m.file_url(f).starts_with("https://huggingface.co/"));
            }
        }
        assert_eq!(find("omnivoice-q8").unwrap().total_size(), 945_284_608);
    }
}
