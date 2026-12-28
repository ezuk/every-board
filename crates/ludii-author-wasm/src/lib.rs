//! The checker for authors of games, for Node and browsers. `packages/author` wraps it.

use std::collections::BTreeMap;

use ludii_author::command;
use ludii_core::text::Library;
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

/// The checker with its ready-made definitions.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Checker(Library);

#[wasm_bindgen]
impl Checker {
    /// Reads the definitions, which are JSON with the path and the text of each file.
    #[wasm_bindgen(constructor)]
    pub fn new(definitions: &str) -> Result<Checker, JsError> {
        let files: BTreeMap<String, String> = serde_json::from_str(definitions)?;
        let mut library = Library::new();
        for (name, text) in &files {
            library.add_definition(name, text)?;
        }
        Ok(Self(library))
    }

    /// The names of the files that a command line needs.
    pub fn needs(args: Vec<String>) -> Vec<String> {
        command::needs(&args)
    }

    /// Runs a command with the names and the texts of the files that it needs.
    pub fn run(&self, args: Vec<String>, names: Vec<String>, texts: Vec<String>) -> Answer {
        let files = names.into_iter().zip(texts).collect();
        Answer(command::run(&args, &files, &self.0))
    }
}

/// What a command has to say.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Answer(command::Answer);

#[wasm_bindgen]
impl Answer {
    /// What to print.
    #[wasm_bindgen(getter)]
    pub fn text(&self) -> String {
        self.0.text.clone()
    }

    /// 0 if all is well, 1 if something is wrong with the file, 2 if the command was not understood.
    #[wasm_bindgen(getter)]
    pub fn code(&self) -> u8 {
        self.0.code
    }

    /// The name of a file to write, if there is one.
    #[wasm_bindgen(getter, js_name = fileName)]
    pub fn file_name(&self) -> Option<String> {
        self.0.file.as_ref().map(|(name, _)| name.clone())
    }

    /// The content of that file.
    #[wasm_bindgen(getter)]
    pub fn file(&self) -> Option<Vec<u8>> {
        self.0.file.as_ref().map(|(_, content)| content.clone())
    }
}
