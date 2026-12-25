fn main() {
    println!("cargo:rerun-if-env-changed=VELA_SDL_LIB");
    if let Ok(path) = std::env::var("VELA_SDL_LIB") {
        println!("cargo:rustc-link-search=native={path}");
    }
}
