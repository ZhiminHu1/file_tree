use crate::model::TreeNode;

pub fn print_tree(root: &TreeNode) {
    println!("{}", root.info.name);
    print_children(&root.children, "");
}

fn print_children(children: &[TreeNode], prefix: &str) {
    for (index, child) in children.iter().enumerate() {
        let is_last = index + 1 == children.len();
        let branch = if is_last {"└── "} else {"├── "};

        println!("{}{}{}", prefix, branch, child.info.name);

        let next_prefix = if is_last {
            format!("{}    ", prefix)
        } else {
            format!("{}│   ", prefix)
        };
        
        print_children(&child.children, &next_prefix);
    }
}