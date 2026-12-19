#ifndef AppVersion
  #define AppVersion "0.3.0"
#endif

[Setup]
AppId={{B6E8B2D4-9F4C-4B6E-8B5F-6E9D8A21A100}
AppName=MD Reader
AppVersion={#AppVersion}
UninstallDisplayName=MD Reader
AppPublisher=miqbalfr12
AppPublisherURL=https://github.com/miqbalfr12/md-reader
AppSupportURL=https://github.com/miqbalfr12/md-reader/issues
AppUpdatesURL=https://github.com/miqbalfr12/md-reader/releases
DefaultDirName={localappdata}\Programs\MD Reader
DefaultGroupName=MD Reader
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
AllowNoIcons=yes
LicenseFile=..\LICENSE
OutputDir=..\dist\installer
OutputBaseFilename=md-reader-v{#AppVersion}-win64-setup
SetupIconFile=..\assets\icons\app.ico
UninstallDisplayIcon={app}\md-reader.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "assocmd"; Description: "Register Open-With for Markdown (.md) and folder context menu"; GroupDescription: "Windows Integration:"
Name: "defaultmd"; Description: "Set MD Reader as default app and file icon for .md, .markdown, and .mdown files"; GroupDescription: "Windows Integration:"
Name: "win11menu"; Description: "Add 'Open with MD Reader' to Windows 11 Explorer top-level context menu (one-time admin cert prompt)"; GroupDescription: "Windows Integration:"; MinVersion: 10.0.22000

[Files]
Source: "..\target\release\md-reader.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\md_shell_ext.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\shell-ext\target\release\md_shell_ext.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\shell-ext\target\sparse-dist\Assets\*"; DestDir: "{app}\Assets"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "..\shell-ext\target\sparse-dist\resources.pri"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\shell-ext\target\sparse-dist\md-reader-shell.msix"; DestDir: "{app}\shell-ext"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\shell-ext\target\sparse-dist\md-reader-local.cer"; DestDir: "{app}\shell-ext"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\scripts\register-open-with.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\scripts\unregister-open-with.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\scripts\install-win11-menu.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\scripts\register-win11-menu.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\scripts\unregister-win11-menu.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\shell-ext\package\*"; DestDir: "{app}\shell-ext\package"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\MD Reader"; Filename: "{app}\md-reader.exe"; AppUserModelID: "miqbalfr12.MDReader"
Name: "{group}\Uninstall MD Reader"; Filename: "{uninstallexe}"
Name: "{autodesktop}\MD Reader"; Filename: "{app}\md-reader.exe"; AppUserModelID: "miqbalfr12.MDReader"; Tasks: desktopicon

[Registry]
; ProgId for Markdown documents
Root: HKCU; Subkey: "Software\Classes\MDReader.Markdown"; ValueType: string; ValueName: ""; ValueData: "Markdown Document"; Flags: uninsdeletekey; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\MDReader.Markdown\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\md-reader.exe"",0"; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\MDReader.Markdown\shell\open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\md-reader.exe"",0"; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\MDReader.Markdown\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\md-reader.exe"" ""%1"""; Tasks: assocmd

; Applications registration for Windows "Open with"
Root: HKCU; Subkey: "Software\Classes\Applications\md-reader.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "MD Reader"; Flags: uninsdeletekey; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Applications\md-reader.exe\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\md-reader.exe"",0"; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Applications\md-reader.exe\SupportedTypes"; ValueType: string; ValueName: ".md"; ValueData: ""; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Applications\md-reader.exe\SupportedTypes"; ValueType: string; ValueName: ".markdown"; ValueData: ""; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Applications\md-reader.exe\SupportedTypes"; ValueType: string; ValueName: ".mdown"; ValueData: ""; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Applications\md-reader.exe\shell\open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\md-reader.exe"",0"; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Applications\md-reader.exe\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\md-reader.exe"" ""%1"""; Tasks: assocmd

; OpenWithProgids
Root: HKCU; Subkey: "Software\Classes\.md\OpenWithProgids"; ValueType: binary; ValueName: "MDReader.Markdown"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\.markdown\OpenWithProgids"; ValueType: binary; ValueName: "MDReader.Markdown"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\.mdown\OpenWithProgids"; ValueType: binary; ValueName: "MDReader.Markdown"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assocmd

; Default app & file icon when no Windows UserChoice overrides it
Root: HKCU; Subkey: "Software\Classes\.md"; ValueType: string; ValueName: ""; ValueData: "MDReader.Markdown"; Flags: uninsdeletevalue; Tasks: defaultmd
Root: HKCU; Subkey: "Software\Classes\.md"; ValueType: string; ValueName: "Content Type"; ValueData: "text/markdown"; Tasks: defaultmd
Root: HKCU; Subkey: "Software\Classes\.md"; ValueType: string; ValueName: "PerceivedType"; ValueData: "text"; Tasks: defaultmd
Root: HKCU; Subkey: "Software\Classes\.markdown"; ValueType: string; ValueName: ""; ValueData: "MDReader.Markdown"; Flags: uninsdeletevalue; Tasks: defaultmd
Root: HKCU; Subkey: "Software\Classes\.markdown"; ValueType: string; ValueName: "Content Type"; ValueData: "text/markdown"; Tasks: defaultmd
Root: HKCU; Subkey: "Software\Classes\.markdown"; ValueType: string; ValueName: "PerceivedType"; ValueData: "text"; Tasks: defaultmd
Root: HKCU; Subkey: "Software\Classes\.mdown"; ValueType: string; ValueName: ""; ValueData: "MDReader.Markdown"; Flags: uninsdeletevalue; Tasks: defaultmd
Root: HKCU; Subkey: "Software\Classes\.mdown"; ValueType: string; ValueName: "Content Type"; ValueData: "text/markdown"; Tasks: defaultmd
Root: HKCU; Subkey: "Software\Classes\.mdown"; ValueType: string; ValueName: "PerceivedType"; ValueData: "text"; Tasks: defaultmd

; Windows Default Apps capabilities registration
Root: HKCU; Subkey: "Software\MDReader\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "MD Reader"; Flags: uninsdeletekey; Tasks: assocmd
Root: HKCU; Subkey: "Software\MDReader\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Lightweight Markdown Reader & PDF Exporter"; Tasks: assocmd
Root: HKCU; Subkey: "Software\MDReader\Capabilities\FileAssociations"; ValueType: string; ValueName: ".md"; ValueData: "MDReader.Markdown"; Tasks: assocmd
Root: HKCU; Subkey: "Software\MDReader\Capabilities\FileAssociations"; ValueType: string; ValueName: ".markdown"; ValueData: "MDReader.Markdown"; Tasks: assocmd
Root: HKCU; Subkey: "Software\MDReader\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mdown"; ValueData: "MDReader.Markdown"; Tasks: assocmd
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "MD Reader"; ValueData: "Software\MDReader\Capabilities"; Flags: uninsdeletevalue; Tasks: assocmd

; Clean up legacy MDViewer folder context menu entries if present
Root: HKCU; Subkey: "Software\Classes\Directory\shell\MDViewer"; Flags: deletekey dontcreatekey; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\MDViewer"; Flags: deletekey dontcreatekey; Tasks: assocmd

; Folder & background right-click menu ("Show more options" on Windows 11)
Root: HKCU; Subkey: "Software\Classes\Directory\shell\MDReader"; ValueType: string; ValueName: ""; ValueData: "Open with MD Reader"; Flags: uninsdeletekey; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Directory\shell\MDReader"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\md-reader.exe"",0"; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Directory\shell\MDReader\command"; ValueType: string; ValueName: ""; ValueData: """{app}\md-reader.exe"" ""%1"""; Tasks: assocmd

Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\MDReader"; ValueType: string; ValueName: ""; ValueData: "Open with MD Reader"; Flags: uninsdeletekey; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\MDReader"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\md-reader.exe"",0"; Tasks: assocmd
Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\MDReader\command"; ValueType: string; ValueName: ""; ValueData: """{app}\md-reader.exe"" ""%V"""; Tasks: assocmd

[Run]
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File ""{app}\scripts\install-win11-menu.ps1"" -AppDir ""{app}"" -QuietOnCancel"; Flags: runhidden waituntilterminated; Tasks: win11menu
Filename: "{app}\md-reader.exe"; Description: "{cm:LaunchProgram,MD Reader}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File ""{app}\scripts\unregister-win11-menu.ps1"""; Flags: runhidden waituntilterminated; RunOnceId: "UnregisterWin11Menu"
