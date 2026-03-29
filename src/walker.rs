use crate::model::{EntryInfo, EntryKind, TreeNode};
use std::fs;
use std::io;
use std::path::Path;


pub fn build_tree(path: &Path)-> io::Result<TreeNode> {
    let metadata = fs::metadata(path)?;
    let kind = if metadata.is_dir() {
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