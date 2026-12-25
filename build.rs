//! Puts the icon and the details shown in the file's properties into the program.

fn main() {
    println!("cargo:rerun-if-changed=assets/eskop.ico");
    if std::env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_language(0x0409) // English
        .set_icon("assets/eskop.ico")
        .set("ProductName", "Eskop")
        .set("FileDescription", "Eskop - email app")
        .set("Comments", env!("CARGO_PKG_DESCRIPTION"))
        .set("LegalCopyright", "MIT License")
        .set("InternalName", "eskop")
        .set("OriginalFilename", "Eskop.exe");
    res.compile().expect("could not add the icon and file details");
}
