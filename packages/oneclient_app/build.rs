fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/icon.ico");

        let version = env!("CARGO_PKG_VERSION");
        res.set("CompanyName", "BoltMC-server");
        res.set("ProductName", "Bolt Client");
        res.set("FileDescription", "Bolt Client Minecraft Launcher");
        res.set("LegalCopyright", "© 2023–2027 Polyfrost and Contributors; Bolt Client contributors");
        res.set("OriginalFilename", "oneclient_app.exe");
        res.set("InternalName", "oneclient_app");
        res.set("FileVersion", version);
        res.set("ProductVersion", version);

        res.compile()
            .expect("failed to embed Windows icon resource");
    }
}
