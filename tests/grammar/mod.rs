//! Gets the grammar that Zed will build: the commit of `extension.toml`, fetched once into `target`.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use flate2::read::GzDecoder;
use tree_sitter::Language;
use tree_sitter_loader::{CompileConfig, Loader};

pub fn load() -> Language {
    static LANGUAGE: OnceLock<Language> = OnceLock::new();
    LANGUAGE.get_or_init(build).clone()
}

fn build() -> Language {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("extension.toml");
    let manifest: toml::Table = fs::read_to_string(manifest).unwrap().parse().unwrap();
    let grammar = &manifest["grammars"]["snacc"];
    let repository = grammar["repository"].as_str().unwrap();
    let commit = grammar["commit"].as_str().unwrap();

    let temporary = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = fetch(repository, commit, temporary);
    let library = temporary.join(format!("{commit}.{}", std::env::consts::DLL_EXTENSION));
    let mut config = CompileConfig::new(&source, None, Some(library));
    config.name = "snacc".into();
    Loader::new()
        .unwrap()
        .load_language_at_path(config)
        .unwrap()
}

fn fetch(repository: &str, commit: &str, into: &Path) -> PathBuf {
    let name = repository.rsplit('/').next().unwrap();
    let source = into.join(format!("{name}-{commit}")).join("src");
    if !source.join("parser.c").exists() {
        let url = format!("{repository}/archive/{commit}.tar.gz");
        let mut response = ureq::get(&url)
            .call()
            .unwrap_or_else(|error| panic!("{url}: {error}"));
        let archive = GzDecoder::new(response.body_mut().as_reader());
        tar::Archive::new(archive).unpack(into).unwrap();
    }
    source
}
