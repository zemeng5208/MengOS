//! 文件读写的小工具：权限、原子写、损坏备份。
//!
//! 规则：**目录 0700、文件 0600**；写入先写临时文件再 `rename`，避免写一半断电留下坏文件；
//! 读到坏文件就备份成 `<文件名>.broken-<时间>`，然后当默认值处理，**绝不崩溃**。

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// 建目录并设成 0700。
pub fn ensure_dir(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    let mut permissions = fs::metadata(path)?.permissions();
    permissions.set_mode(0o700);
    fs::set_permissions(path, permissions)
}

/// 读文件；不存在返回 `Ok(None)`（不是错误）。
pub fn read_optional(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// 原子写一个 0600 文件。
pub fn write_private(path: &Path, contents: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        ensure_dir(parent)?;
    }
    let temporary = path.with_extension("tmp-write");
    {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&temporary)?;
        file.write_all(contents.as_bytes())?;
        file.flush()?;
        let _ = file.sync_all();
    }
    fs::rename(&temporary, path)?;
    let mut permissions = fs::metadata(path)?.permissions();
    permissions.set_mode(0o600);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

/// 往 0600 文件末尾追加一行。
pub fn append_private(path: &Path, line: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        ensure_dir(parent)?;
    }
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(path)?;
    let mut buffer = String::with_capacity(line.len() + 1);
    buffer.push_str(line);
    buffer.push('\n');
    file.write_all(buffer.as_bytes())?;
    file.flush()
}

/// 把坏文件改名成 `<文件名>.broken-<时间>`；成功返回新路径。
pub fn backup_broken(path: &Path) -> Option<PathBuf> {
    if !path.exists() {
        return None;
    }
    let target = PathBuf::from(format!(
        "{}.broken-{}",
        path.display(),
        crate::text::now_epoch()
    ));
    fs::rename(path, &target).ok()?;
    Some(target)
}

/// 统一拼「文件损坏」的警告文字。
pub fn broken_warning(path: &Path, backup: Option<&Path>, reason: &str) -> String {
    match backup {
        Some(backup) => format!(
            "文件 {} 损坏（{reason}），已备份为 {}，本次使用默认值",
            path.display(),
            backup.display()
        ),
        None => format!("文件 {} 损坏（{reason}），本次使用默认值", path.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn temp_dir(name: &str) -> PathBuf {
        let root = std::env::temp_dir()
            .join("mengos-featherbot-tests")
            .join(name);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("建临时目录");
        root
    }

    #[test]
    fn write_private_creates_file_with_0600() {
        let dir = temp_dir("fsutil-write");
        let path = dir.join("secret.txt");
        write_private(&path, "hello").expect("能写");
        let mode = fs::metadata(&path).expect("有元数据").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "文件权限应当是 0600");
        assert_eq!(
            read_optional(&path).expect("能读").as_deref(),
            Some("hello")
        );
        assert!(
            !path.with_extension("tmp-write").exists(),
            "临时文件应当已经被 rename 掉"
        );
    }

    #[test]
    fn ensure_dir_sets_0700_and_append_adds_lines() {
        let dir = temp_dir("fsutil-append").join("nested");
        ensure_dir(&dir).expect("能建目录");
        let mode = fs::metadata(&dir).expect("有元数据").permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "目录权限应当是 0700");

        let path = dir.join("usage.jsonl");
        append_private(&path, "第一行").expect("能追加");
        append_private(&path, "第二行").expect("能追加");
        let text = read_optional(&path).expect("能读").expect("有内容");
        assert_eq!(text, "第一行\n第二行\n");
        let mode = fs::metadata(&path).expect("有元数据").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn backup_broken_renames_the_file() {
        let dir = temp_dir("fsutil-backup");
        let path = dir.join("bots.json");
        fs::write(&path, "{坏的").expect("能写");
        let backup = backup_broken(&path).expect("能备份");
        assert!(!path.exists(), "原文件应当被移走");
        assert!(backup.exists(), "备份文件应当存在");
        assert!(
            backup.to_string_lossy().contains(".broken-"),
            "备份文件名应当带 .broken-：{}",
            backup.display()
        );
    }
}
