mod walker;
mod render;
mod model;

use std::env;
use std::path::PathBuf; 
fn main() {
    let target = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(||PathBuf::from("."));

    match walker::build_tree(&target) {
        Ok(root) => {
            render::print_tree(&root);
        }
        Err(err) => {
            eprintln!("err invaild path {:?}: {}", target, err);
            std::process::exit(1);
        }
    }

}