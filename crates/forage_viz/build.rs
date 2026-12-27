//! Gives its icon to the Windows program.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon/icon.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("../../assets/icon/icon.ico")
        .compile()
        .expect("the icon can be added to the program");
}
