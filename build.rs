fn main() {
    if cfg!(target_os = "windows") {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/pdf.ico");
        res.compile().expect("Gagal menyematkan ikon pdf.ico ke executable");
    }
}