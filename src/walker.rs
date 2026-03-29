use crate::model::{EntryInfo, EntryKind, TreeNode};
use std::fs;
use std::io;
use std::path::Path;


pub fn build_tree(path: &Path)-> io::Result<TreeNode> {
    // Don't follow symlinks when deciding whether to recurse.
    let metadata = fs::symlink_metadata(path)?;
    let file_type = metadata.file_type();

    let kind = if file_type.is_dir() {
        EntryKind::Dir
    }else{
        EntryKind::File
    };


    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());

    let mut node = TreeNode {
        info : EntryInfo {
            name,
            path: path.to_path_buf(),
            kind: kind.clone(),
            size: metadata.len(),
        },
        children: Vec::new(),
    };
    if kind == EntryKind::Dir {
        let entries = fs::read_dir(path)?;
        let mut children = Vec::new();
        for entry_result in entries {
            match entry_result {
                Ok(entry) => {
                    let child_path = entry.path();

                    match build_tree(&child_path) {
                        Ok(child_node) => {
                            children.push(child_node);
                        },
                        Err(err) => {
                            eprintln!("err reading path {:?}: {}", child_path, err);
                        }
                    }
                },
                Err(err) => {
                    eprintln!("err reading directory {:?}: {}", path, err);
                }
            }
        }
        node.children = children;
    };
    Ok(node)
}
#[cfg(test)]
mod tests {
    use super::build_tree;
    use crate::model::EntryKind;
    use std::fs::{self, File};
    use std::io;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[cfg(unix)]
    #[test]
    fn does_not_recurse_into_directory_symlink() -> io::Result<()> {
        use std::os::unix::fs::symlink;

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before unix epoch")
            .as_nanos();

        let root = std::env::temp_dir().join(format!("file_tree_symlink_test_{unique}"));
        let real_dir = root.join("real");
        let real_file = real_dir.join("child.txt");
        let link_dir = root.join("link");

        fs::create_dir(&root)?;
        fs::create_dir(&real_dir)?;
        File::create(&real_file)?;
        symlink(&real_dir, &link_dir)?;

        let tree = build_tree(&root)?;
        let link_node = tree
            .children
            .iter()
            .find(|node| node.info.name == "link")
            .expect("link node should exist");

        assert_eq!(link_node.info.kind, EntryKind::File);
        assert!(link_node.children.is_empty());

        fs::remove_file(&link_dir)?;
        fs::remove_file(&real_file)?;
        fs::remove_dir(&real_dir)?;
        fs::remove_dir(&root)?;
        Ok(())
    }
}
