#[cfg(not(target_arch = "wasm32"))]
fn main() {
    rune_flap::run();
}
#[cfg(target_arch = "wasm32")]
fn main() {}
