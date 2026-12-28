//! Writing the files of the user.

use std::path::PathBuf;

use forage_viz::files::write;

fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("files_{name}"));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn names(folder: &PathBuf) -> Vec<String> {
    let entries = std::fs::read_dir(folder).unwrap();
    entries
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn files_are_created_then_replaced_and_nothing_else_is_left() {
    let folder = folder("replaced").join("new");
    let path = folder.join("settings.toml");
    write(&path, "a long first text").unwrap();
    write(&path, "second").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "second");
    assert_eq!(names(&folder), ["settings.toml"]);
}

#[test]
fn a_failed_write_leaves_the_former_file() {
    let folder = folder("failed");
    let path = folder.join("palettes.toml");
    write(&path, "precious").unwrap();
    // The place of the unfinished file is taken: it cannot be written.
    std::fs::create_dir(folder.join("palettes.toml.part")).unwrap();
    assert!(write(&path, "new").is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "precious");
}

#[cfg(unix)]
#[test]
fn a_link_stays_a_link() {
    let folder = folder("link");
    let (real, link) = (folder.join("real.toml"), folder.join("link.toml"));
    std::fs::write(&real, "old").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    write(&link, "new").unwrap();
    assert!(link.is_symlink());
    assert_eq!(std::fs::read_to_string(&real).unwrap(), "new");
}
