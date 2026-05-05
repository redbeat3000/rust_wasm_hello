use wasm_bindgen::prelude::*;

// Import the `window.alert` function from the Web.
#[wasm_bindgen]
extern "C" {
    pub fn alert(s: &str);
}

// Export a `greet` function to JavaScript.
#[wasm_bindgen]
pub fn greet(name: &str) {
    alert(&format!("Hello from Rust WebAssembly, {}!", name));
}
