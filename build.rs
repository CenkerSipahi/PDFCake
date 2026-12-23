fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/icon.ico");
        res.set("ProductName", "PDFCake");
        res.set("FileDescription", "PDFCake — Lightweight Native Rust PDF Studio");
        res.set("CompanyName", "Cenker Sipahi");
        res.set("LegalCopyright", "Copyright (c) 2026 Cenker Sipahi. MIT License.");
        res.set("OriginalFilename", "PDFCake.exe");
        res.compile().expect("Failed to embed Windows PE resources");
    }
}
