// Records the target triple so `funcspec upgrade` downloads the release
// archive built for the same platform (e.g. musl vs gnu on Linux).
fn main() {
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo:rustc-env=FUNCSPEC_TARGET={target}");
    println!("cargo:rerun-if-changed=build.rs");
    // Locale YAML is embedded by rust_i18n::i18n!; rebuild when it changes.
    println!("cargo:rerun-if-changed=locales");
}
