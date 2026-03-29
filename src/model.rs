use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind{
    File, 
    Dir,
}

#[derive(Debug, Clone)]
pub struct EntryInfo {
    pub name: String,
    pub path: PathBuf,
    pub kind: EntryKind,
    pub size: u64,
}

#[derive(Debug, Clone)] 
pub struct TreeNode {
    pub info: EntryInfo,
    pub children: Vec<TreeNode>,
}

