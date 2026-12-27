//! Folder of the packaged application.

use std::ffi::OsString;

use forage_viz::home::folder;

#[test]
fn it_is_in_the_folder_of_the_user() {
    let path = folder(|name| Some(OsString::from(format!("/{name}")))).unwrap();
    assert!(path.ends_with("AntColony"));
    let parent = if cfg!(target_os = "macos") {
        "/HOME"
    } else if cfg!(windows) {
        "/APPDATA"
    } else {
        "/XDG_DATA_HOME"
    };
    assert!(path.starts_with(parent), "{}", path.display());
}

#[test]
fn without_a_user_there_is_none() {
    assert!(folder(|_| None).is_none());
    assert!(folder(|_| Some(OsString::new())).is_none());
}
