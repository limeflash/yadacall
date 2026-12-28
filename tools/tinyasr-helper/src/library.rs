use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use flate2::read::GzDecoder;
use tinyasr::{Files, Models, lid};

use crate::protocol::Pack;

const MAX_THREADS: usize = 4;
/// Dictation goes back and forth between two languages at most, more models only take memory.
const KEPT: usize = 2;

/// The models on disk and the ones in memory.
pub struct Library {
    assets: PathBuf,
    vad: Vec<u8>,
    threads: usize,
    languages: Option<Rc<lid::Model>>,
    loaded: Vec<(PathBuf, bool, Rc<Models>)>,
}

impl Library {
    pub fn open(assets: PathBuf) -> Result<Self, String> {
        Ok(Self {
            vad: unpack(&assets.join("silero_vad.onnx.gz"))?,
            threads: std::thread::available_parallelism()
                .map_or(1, |cores| cores.get().div_ceil(2).min(MAX_THREADS)),
            assets,
            languages: None,
            loaded: Vec::new(),
        })
    }

    pub fn model(&mut self, path: &Path, paragraphs: bool) -> Result<Rc<Models>, String> {
        let known = self
            .loaded
            .iter()
            .position(|(at, with, _)| at == path && *with == paragraphs);
        let entry = match known {
            Some(index) => self.loaded.remove(index),
            None => (path.to_owned(), paragraphs, self.load(path, paragraphs)?),
        };
        let models = entry.2.clone();
        self.loaded.insert(0, entry);
        self.loaded.truncate(KEPT);
        Ok(models)
    }

    fn load(&self, path: &Path, paragraphs: bool) -> Result<Rc<Models>, String> {
        let mut models = Models::load(Files {
            asr: &unpack(path)?,
            vad: &self.vad,
        })?;
        models.set_threads(self.threads);
        if paragraphs {
            models.set_para(Some(&unpack(&self.assets.join("tinypar.tpar.gz"))?))?;
        }
        Ok(Rc::new(models))
    }

    /// The likeliest of the packs' languages, or `None` while no speech is heard.
    pub fn detect(&mut self, audio: &[f32], packs: &[Pack]) -> Result<Option<String>, String> {
        let model = match &self.languages {
            Some(model) => model.clone(),
            None => {
                let mut model =
                    lid::Model::from_bytes(&unpack(&self.assets.join("tinylid.bin.gz"))?)?;
                model.set_vad(&self.vad)?;
                model.set_threads(self.threads);
                self.languages.insert(Rc::new(model)).clone()
            }
        };
        let candidates: Vec<&str> = packs
            .iter()
            .flat_map(|pack| pack.languages.iter().map(String::as_str))
            .collect();
        Ok(model
            .detect(audio, &candidates)
            .map(|(language, _)| language))
    }
}

pub fn pack_for<'p>(packs: &'p [Pack], language: &str) -> Option<&'p Pack> {
    packs.iter().find(|pack| {
        pack.languages
            .iter()
            .any(|code| same_language(code, language))
    })
}

fn same_language(code: &str, wanted: &str) -> bool {
    code.eq_ignore_ascii_case(wanted)
        || code
            .split(['-', '_'])
            .next()
            .is_some_and(|base| base.eq_ignore_ascii_case(wanted))
}

fn unpack(path: &Path) -> Result<Vec<u8>, String> {
    let failed = |error: std::io::Error| format!("{}: {error}", path.display());
    let file = File::open(path).map_err(failed)?;
    let mut bytes = Vec::new();
    GzDecoder::new(BufReader::with_capacity(1 << 20, file))
        .read_to_end(&mut bytes)
        .map_err(failed)?;
    Ok(bytes)
}
