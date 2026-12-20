fn main() {
    slint_build::compile("ui/app.slint").expect("Gagal mengompilasi file UI Slint");

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let dll_src = std::path::Path::new(&manifest_dir).join("pdfium.dll");
    let editor_src = std::path::Path::new(&manifest_dir)
        .join("assets")
        .join("patch_editor.html");
    let ico_src = std::path::Path::new(&manifest_dir)
        .join("assets")
        .join("pdf.ico");
    println!("cargo:rerun-if-changed=assets/patch_editor.html");
    println!("cargo:rerun-if-changed=assets/pdf.ico");

    if let Ok(out_dir) = std::env::var("OUT_DIR") {
        if let Some(target_dir) = std::path::Path::new(&out_dir).ancestors().nth(3) {
            if dll_src.exists() {
                let _ = std::fs::copy(&dll_src, target_dir.join("pdfium.dll"));
            }
            if editor_src.exists() {
                let _ = std::fs::copy(&editor_src, target_dir.join("patch_editor.html"));
            }
            if ico_src.exists() {
                let _ = std::fs::copy(&ico_src, target_dir.join("pdf.ico"));
            }
        }
    }

    if cfg!(target_os = "windows") {
        let icon_path = std::path::Path::new(&manifest_dir)
            .join("assets")
            .join("pdf.ico");
        let mut res = winres::WindowsResource::new();
        res.set_icon(icon_path.to_str().unwrap());
        res.set_manifest(r#"
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}" />
      <supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}" />
      <supportedOS Id="{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}" />
      <supportedOS Id="{35138b9a-5d96-4fbd-8e2d-a2440225f93a}" />
    </application>
  </compatibility>
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
    </asmv3:windowsSettings>
  </asmv3:application>
</assembly>
"#);
        res.compile().expect("Gagal menyematkan resource Windows");
    }
}
