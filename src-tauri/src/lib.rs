#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::io::Write;

const MAX_CONTENT_SIZE: usize = 10 * 1024 * 1024; // 10 MB

#[tauri::command]
fn create_markdown_file(title: String, content: String, path: String) -> Result<(), String> {
    // Sanitize title: remove illegal filename characters, control characters,
    // BiDi overrides, zero-width chars, and full-width lookalikes
    let sanitized_title = title
        .trim()
        .chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
                // BiDi overrides and zero-width characters
                && !matches!(*c as u32,
                    0x200B..=0x200F |
                    0x202A..=0x202E |
                    0x2060..=0x2064 |
                    0xFEFF
                )
                // Full-width lookalikes of blocked chars
                && !matches!(c, '\u{FF0F}' | '\u{FF3C}' | '\u{FF1A}' | '\u{FF0A}'
                    | '\u{FF1F}' | '\u{FF02}' | '\u{FF1C}' | '\u{FF1E}' | '\u{FF5C}')
        })
        .collect::<String>();

    if sanitized_title.is_empty() {
        return Err("标题不能为空或只含非法字符".to_string());
    }

    // Content size limit (bytes)
    if content.len() > MAX_CONTENT_SIZE {
        return Err("内容超过 10MB 限制".to_string());
    }

    // Validate path: must be an existing directory
    let dir = PathBuf::from(&path);
    if !dir.is_dir() {
        return Err("所选文件夹不存在或不是文件夹".to_string());
    }

    // Canonicalize to prevent path traversal
    let canonical_dir = dir
        .canonicalize()
        .map_err(|_| "无法解析文件夹路径".to_string())?;

    let file_path = canonical_dir.join(format!("{}.md", sanitized_title));

    // Post-join containment check
    if !file_path.starts_with(&canonical_dir) {
        return Err("非法文件路径".to_string());
    }

    // Atomic file creation — fails if file already exists
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file_path)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                format!("文件已存在: {}", file_path.display())
            } else {
                format!("写入文件失败: {}", e)
            }
        })?;

    f.write_all(content.as_bytes())
        .map_err(|e| format!("写入文件失败: {}", e))?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![create_markdown_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}