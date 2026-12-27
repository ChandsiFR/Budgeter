//! Embed the Budgeter icon and version metadata into the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "Budgeter");
    res.set("FileDescription", "Budgeter - simple monthly budget");
    res.set("InternalName", "Budgeter");
    res.set("OriginalFilename", "Budgeter.exe");
    res.set_language(0x0409);
    if let Err(err) = res.compile() {
        println!("cargo:warning=could not embed the Windows icon: {err}");
    }
}
