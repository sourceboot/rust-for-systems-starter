// Lab 11 — your four tests of the two binaries go here. Until then nothing
// calls this helper, so the `allow` keeps every earlier lab's build quiet.

#[allow(dead_code)]
fn fixture_path(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}
