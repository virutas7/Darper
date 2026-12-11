use std::process::Command;

#[test]
fn an_empty_preload_does_not_mark_the_next_launch_as_warm() {
    let root = std::env::temp_dir().join(format!("darper-empty-preload-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let cache = root.join("cache");
    let result = Command::new(env!("CARGO_BIN_EXE_darper"))
        .args(["preload", "--all", "--record"])
        .current_dir(&root)
        .env("LOCALAPPDATA", &root)
        .env("DARPER_HOME", root.join("home"))
        .env("DARPER_CACHE_DIR", &cache)
        .env("DARPER_DATA_DIR", root.join("data"))
        .env("DARPER_PIPELINE_CACHE_DIR", cache.join("pipelines"))
        .env("DARPER_SHADER_REPLACE", "0")
        .env_remove("DARPER_HOME_PICKED")
        .env_remove("DARPER_CACHE_DIR_PICKED")
        .env_remove("DARPER_DATA_DIR_PICKED")
        .output()
        .unwrap();
    let marked = cache.join("warmed").read_dir().is_ok_and(|mut entries| entries.next().is_some());
    let indexed = cache.join("pipelines/preload-index.bin").is_file();
    std::fs::remove_dir_all(&root).unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    assert!(indexed, "the preload read the test's pipeline folder");
    assert!(!marked, "the next play session can still supply the first pipeline list");
}
