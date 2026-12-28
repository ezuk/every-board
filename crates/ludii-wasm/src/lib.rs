//! Browser adapter for the shared engine.

use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

/// The engine, as the Worker of the website sees it.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Engine(ludii_app::engine::Engine);

#[wasm_bindgen]
impl Engine {
    /// Reads the file with all games.
    #[wasm_bindgen(constructor)]
    pub fn new(pack: &[u8]) -> Result<Engine, JsError> {
        ludii_app::engine::Engine::new(pack).map(Self).map_err(|error| JsError::from(&error))
    }

    /// Carries out one command and returns the answer. Both are JSON.
    pub fn answer(&mut self, request: &str) -> String {
        self.0.answer(request)
    }
}
