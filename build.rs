fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "SearchAnything");
        res.set("FileDescription", "SearchAnything");
        res.set("CompanyName", "cybersecpwner");
        res.set("LegalCopyright", "cybersecpwner");
        if let Err(e) = res.compile() {
            println!("cargo:warning=could not embed the icon: {e}");
        }
    }
}
