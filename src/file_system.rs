use std::{fs};
use std::path::{Path, PathBuf};

pub fn dir_contents(path: &Path) -> Vec<PathBuf> { // read the top level of a dir meant to be recursive (path is borrowed because ownership should stay with main)
    
    let mut found_paths = Vec::new(); // list containing the paths found within the dir

    if let Ok(entries) = fs::read_dir(path) {

        for e in entries.flatten() { // loop through paths in entires

            found_paths.push(e.path()); // add the path to the vec

        }

    }

    found_paths // return the paths found


}