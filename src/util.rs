use std::fs::create_dir_all;
use std::path::Path;

pub(crate) fn create_dir_recursively<P: AsRef<Path>>(path: P) {
    let _ = create_dir_all(path);
}
