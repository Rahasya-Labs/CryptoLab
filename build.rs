//! Turns the lessons into HTML, so that readers do not download a Markdown parser.

use std::{env, fs, path::Path};

#[path = "src/lessons/markdown.rs"]
mod markdown;

fn main() {
    println!("cargo:rerun-if-changed=content");
    println!("cargo:rerun-if-changed=src/lessons/markdown.rs");
    let out = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    for section in fs::read_dir("content").expect("content/ holds the lessons") {
        let section = section.expect("a readable section folder").path();
        let folder = Path::new(&out).join(section.file_name().expect("a folder name"));
        fs::create_dir_all(&folder).expect("OUT_DIR is writable");
        for lesson in fs::read_dir(&section).expect("a section is a folder") {
            let lesson = lesson.expect("a readable lesson").path();
            let source = fs::read_to_string(&lesson).expect("a lesson is UTF-8 text");
            let name = lesson.with_extension("html");
            let name = name.file_name().expect("a file name");
            fs::write(folder.join(name), markdown::render(&source)).expect("OUT_DIR is writable");
        }
    }
}
