//! Recurso de Windows del ejecutable (CR-229): icono de marca y metadatos.
fn main() {
    println!("cargo:rerun-if-changed=assets/twinpad.ico");
    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/twinpad.ico");
        resource.set("ProductName", "Twinpad");
        resource.set("FileDescription", "Twinpad Servidor PC");
        resource.set("ProductVersion", env!("CARGO_PKG_VERSION"));
        resource.set("FileVersion", env!("CARGO_PKG_VERSION"));
        resource.set("CompanyName", "Kanin");
        if let Err(error) = resource.compile() {
            eprintln!("no se pudo compilar el recurso de Windows: {error}");
            std::process::exit(1);
        }
    }
}
