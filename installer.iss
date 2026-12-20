; Inno Setup Script untuk PatchX PDF Studio
; Pastikan sudah menjalankan `cargo build --release` sebelum compile script ini.

[Setup]
AppName=PatchX PDF Studio
AppVersion=0.2.0
AppPublisher=PStdio
DefaultDirName={autopf}\PatchX PDF Studio
DefaultGroupName=PatchX PDF Studio
OutputBaseFilename=PatchX_PDF_Studio_Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile=assets\pdf.ico
UninstallDisplayIcon={app}\patchuri_pdf_studio.exe
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "target\release\patchuri_pdf_studio.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "target\release\pdfium.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "assets\pdf.ico"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "assets\patch_editor.html"; DestDir: "{app}\assets"; Flags: ignoreversion

[Icons]
Name: "{group}\PatchX PDF Studio"; Filename: "{app}\patchuri_pdf_studio.exe"; IconFilename: "{app}\assets\pdf.ico"
Name: "{autodesktop}\PatchX PDF Studio"; Filename: "{app}\patchuri_pdf_studio.exe"; IconFilename: "{app}\assets\pdf.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\patchuri_pdf_studio.exe"; Description: "{cm:LaunchProgram,PatchX PDF Studio}"; Flags: nowait postinstall skipifsilent
