use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Serialize, Deserialize, Default)]
pub struct Dictionary {
    pub name: String,
    pub date: String,
    pub skipped: usize,
    pub error: String,
    pub entries: Vec<(String, String)>,
}

pub fn directory() -> PathBuf {
    super::home().join("imports")
}

pub fn load() -> io::Result<Vec<(PathBuf, Dictionary)>> {
    let dir = directory();
    if !dir.try_exists()? {
        return Ok(vec![]);
    }
    let mut result = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|x| x == "json") && path.is_file() {
            // One damaged source must not disable unrelated dictionaries.
            let dict = match fs::read(&path) {
                Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|_| Dictionary {
                    name: path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    error: "记录损坏，请删除后重新导入".into(),
                    ..Default::default()
                }),
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => Dictionary {
                    name: path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    error: e.to_string(),
                    ..Default::default()
                },
            };
            result.push((path, dict));
        }
    }
    result.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(result)
}
