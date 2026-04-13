/// Entry point for `trunk serve` / `trunk build`.
///
/// `trunk` compiles the lib crate as WASM and wires up the `#[wasm_bindgen(start)]`
/// entry point automatically. This `fn main` acts as a native fallback so the
/// crate can also be `cargo run` for quick syntax checks on the host target.
fn main() {
    portfolio_frontend::start();
}
