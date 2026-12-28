//! What the checker says about typical mistakes. The files in `mistakes` have one or more each, and
//! next to them lies what an author reads about them.

mod common;

use std::fs;

#[test]
fn typical_mistakes_are_explained() {
    let library = common::library();
    let folder = common::root().join("crates/ludii-author/tests/mistakes");
    let files = fs::read_dir(folder).expect("the folder is there");
    let mut paths: Vec<_> = files.map(|entry| entry.expect("it can be read").path()).collect();
    paths.retain(|path| path.extension().is_some_and(|kind| kind == "lud"));
    paths.sort();
    assert!(paths.len() >= 20);
    for path in paths {
        let text = fs::read_to_string(&path).expect("the file can be read");
        let answer = common::run(&library, &["read", "a.lud"], &[("a.lud", &text)]);
        assert_eq!(answer.code, 1, "{}", path.display());
        common::expect_file(&path.with_extension("txt"), &answer.text);
    }
}
