use std::path::PathBuf;

fn env_dir(key: &str) -> Option<PathBuf> {
    std::env::var_os(key).filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub fn data_dir() -> PathBuf {
    env_dir("IMAGEGEN_DATA")
        .or_else(|| env_dir("IMAGEGEN_CC_DATA"))
        .or_else(|| env_dir("CLAUDE_PLUGIN_DATA").filter(|p| p.file_name().is_some_and(|s| s.to_string_lossy().starts_with("imagegen-cc")) && p.is_dir()))
        .unwrap_or_else(|| {
            let root = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
            let legacy = root.join("imagegen-cc");
            if legacy.is_dir() { legacy } else { root.join(env!("CARGO_PKG_NAME")) }
        })
}

pub fn default_output_dir() -> PathBuf {
    dirs::picture_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join(env!("CARGO_PKG_NAME"))
}

pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}
