//! File operations used by AuriFiles. Symlinks are not followed by recursive copy.
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

fn validate_name(name: &str) -> Result<(), String> {
    let path = Path::new(name);
    if name.trim().is_empty() || path.components().count() != 1
        || !matches!(path.components().next(), Some(Component::Normal(_))) {
        return Err("name must be a single non-empty path component".into());
    }
    Ok(())
}

pub fn read_text(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

pub fn write_text(path: &Path, contents: &str) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| format!("cannot inspect {}: {e}", path.display()))?;
    if !metadata.is_file() { return Err("only regular files can be edited".into()); }
    let temp = path.with_extension(format!("aurix-tmp-{}", std::process::id()));
    fs::write(&temp, contents).map_err(|e| format!("cannot write temporary file: {e}"))?;
    fs::set_permissions(&temp, metadata.permissions()).map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("cannot preserve file permissions: {e}")
    })?;
    fs::rename(&temp, path).map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("cannot replace {}: {e}", path.display())
    })
}

pub fn create_file(parent: &Path, name: &str) -> Result<PathBuf, String> {
    validate_name(name)?;
    let path = parent.join(name);
    fs::OpenOptions::new().write(true).create_new(true).open(&path)
        .map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    Ok(path)
}

pub fn create_directory(parent: &Path, name: &str) -> Result<PathBuf, String> {
    validate_name(name)?;
    let path = parent.join(name);
    fs::create_dir(&path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    Ok(path)
}

pub fn rename_entry(path: &Path, new_name: &str) -> Result<PathBuf, String> {
    validate_name(new_name)?;
    let parent = path.parent().ok_or("cannot rename a filesystem root")?;
    let target = parent.join(new_name);
    if target.exists() { return Err(format!("{} already exists", target.display())); }
    fs::rename(path, &target).map_err(|e| format!("cannot rename {}: {e}", path.display()))?;
    Ok(target)
}

/// Delete a regular file or an empty directory. Non-empty directories are never recursively removed.
pub fn delete_entry(path: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| format!("cannot inspect {}: {e}", path.display()))?;
    if metadata.file_type().is_symlink() { return Err("refusing to delete a symbolic link".into()); }
    if metadata.is_dir() {
        fs::remove_dir(path).map_err(|e| format!("cannot delete directory (it must be empty): {e}"))
    } else if metadata.is_file() {
        fs::remove_file(path).map_err(|e| format!("cannot delete file: {e}"))
    } else {
        Err("unsupported filesystem entry type".into())
    }
}

fn copy_tree(source: &Path, target: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(source)?;
    if metadata.file_type().is_symlink() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "symbolic links are not copied"));
    }
    if metadata.is_file() {
        fs::copy(source, target)?;
    } else if metadata.is_dir() {
        fs::create_dir(target)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_tree(&entry.path(), &target.join(entry.file_name()))?;
        }
    } else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "unsupported filesystem entry type"));
    }
    Ok(())
}

pub fn copy_entry(source: &Path, destination_directory: &Path) -> Result<PathBuf, String> {
    let name = source.file_name().ok_or("cannot copy a filesystem root")?;
    let target = destination_directory.join(name);
    let source_real = fs::canonicalize(source).map_err(|e| format!("cannot resolve source: {e}"))?;
    let destination_real = fs::canonicalize(destination_directory).map_err(|e| format!("cannot resolve destination: {e}"))?;
    if destination_real == source_real || destination_real.starts_with(&source_real) {
        return Err("cannot copy a directory into itself".into());
    }
    if target.exists() { return Err(format!("{} already exists", target.display())); }
    copy_tree(source, &target).map_err(|e| {
        let _ = if target.is_dir() { fs::remove_dir_all(&target) } else { fs::remove_file(&target) };
        format!("cannot copy {}: {e}", source.display())
    })?;
    Ok(target)
}

pub fn move_entry(source: &Path, destination_directory: &Path) -> Result<PathBuf, String> {
    let name = source.file_name().ok_or("cannot move a filesystem root")?;
    let target = destination_directory.join(name);
    if target.exists() { return Err(format!("{} already exists", target.display())); }
    fs::rename(source, &target).map_err(|e| format!("cannot move {}: {e}", source.display()))?;
    Ok(target)
}

pub fn search(root: &Path, query: &str, limit: usize) -> Result<Vec<PathBuf>, String> {
    let needle = query.to_lowercase();
    if needle.is_empty() { return Err("search text cannot be empty".into()); }
    let mut results = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0_u8)];
    while let Some((directory, depth)) = stack.pop() {
        if depth > 32 || results.len() >= limit { continue; }
        let entries = fs::read_dir(&directory).map_err(|e| format!("cannot search {}: {e}", directory.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("cannot read search result: {e}"))?;
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path).map_err(|e| format!("cannot inspect search result: {e}"))?;
            if path.file_name().is_some_and(|name| name.to_string_lossy().to_lowercase().contains(&needle)) {
                results.push(path.clone());
                if results.len() >= limit { break; }
            }
            if metadata.is_dir() && !metadata.file_type().is_symlink() { stack.push((path, depth + 1)); }
        }
    }
    results.sort();
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("aurix-files-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TempDir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    #[test]
    fn creates_edits_renames_copies_moves_and_deletes_files() {
        let temp = TempDir::new();
        let file = create_file(&temp.0, "hello.txt").unwrap();
        write_text(&file, "AURIX").unwrap();
        assert_eq!(read_text(&file).unwrap(), "AURIX");
        let renamed = rename_entry(&file, "renamed.txt").unwrap();
        let copies = create_directory(&temp.0, "copies").unwrap();
        let copied = copy_entry(&renamed, &copies).unwrap();
        assert_eq!(read_text(&copied).unwrap(), "AURIX");
        let destination = create_directory(&temp.0, "destination").unwrap();
        let moved = move_entry(&renamed, &destination).unwrap();
        assert!(moved.exists());
        delete_entry(&moved).unwrap();
        delete_entry(&copied).unwrap();
    }

    #[test]
    fn deletes_only_empty_directories_and_rejects_traversal_names() {
        let temp = TempDir::new();
        assert!(create_file(&temp.0, "../escape").is_err());
        let directory = create_directory(&temp.0, "folder").unwrap();
        create_file(&directory, "child").unwrap();
        assert!(delete_entry(&directory).is_err());
    }

    #[test]
    fn searches_nested_names() {
        let temp = TempDir::new();
        let nested = create_directory(&temp.0, "nested").unwrap();
        create_file(&nested, "needle.txt").unwrap();
        assert_eq!(search(&temp.0, "needle", 10).unwrap().len(), 1);
    }
}
