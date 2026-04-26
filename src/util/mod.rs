use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub struct R<T> {
    pub code: i32,
    pub message: String,
    pub data: Option<T>,
}

impl<T: Serialize> R<T> {
    pub fn ok(data: T) -> Self {
        R {
            code: 200,
            message: "success".to_string(),
            data: Some(data),
        }
    }
}

impl<T> R<T> {
    pub fn error(message: String) -> Self {
        R {
            code: 500,
            message,
            data: None,
        }
    }
}

pub async fn copy_file_to_static(source_path: &str, suffix: &str) -> std::io::Result<String> {
    let source = Path::new(source_path);
    let file_stem = source.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let extension = source.extension().and_then(|s| s.to_str()).unwrap_or("");
    let file_name = if extension.is_empty() {
        format!("{}{}", file_stem, suffix)
    } else {
        format!("{}{}.{}", file_stem, suffix, extension)
    };
    let static_dir = Path::new("static");
    let dest_path = static_dir.join(&file_name);
    tokio::fs::copy(source, &dest_path).await?;
    Ok(dest_path.to_string_lossy().to_string())
}

pub async fn delete_file(path: &str) -> std::io::Result<()> {
    tokio::fs::remove_file(path).await
}
