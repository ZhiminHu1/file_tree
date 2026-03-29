pub mod model;
pub mod render;
pub mod walker;

#[cfg(test)]
mod tests {
    use super::model::EntryKind;
    use super::walker::build_tree;
    use std::fs::{self, File};
    use std::io;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn build_tree_collects_children_for_directory() -> io::Result<()> {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before unix epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("file_tree_test_{unique}"));
        let child = root.join("child.txt");

        fs::create_dir(&root)?;
        File::create(&child)?;

        let tree = build_tree(&root)?;

        assert_eq!(tree.info.kind, EntryKind::Dir);
        assert_eq!(tree.children.len(), 1);
        assert_eq!(tree.children[0].info.name, "child.txt");
        assert_eq!(tree.children[0].info.kind, EntryKind::File);

        fs::remove_file(&child)?;
        fs::remove_dir(&root)?;
        Ok(())
    }
}
