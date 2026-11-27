use directories::ProjectDirs;
use std::fs;
mod backend;
fn main() {
    /*

        Welcome to your TODO List:

        Augments:
        1. --create : Create a new TODO List
        2. --list : View my TODO Lists
        3. --help : See available augments

    */

    // resolve app data dir and build the path to data.json for persistant data
    let proj = ProjectDirs::from("", "", "to_do_cli").unwrap();
    let dir = proj.data_dir();
    if let Err(e) = fs::create_dir_all(dir) {
        eprintln!("count not create dir: {e}");
        return;
    }

    let path = dir.join("data.json");

    // load existing data or create new data
    let mut store = backend::load(&path);
}
