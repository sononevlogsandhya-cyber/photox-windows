; Photo X installer (Inno Setup). Registers a file icon for each format.
[Setup]
AppId={{B5E1C2A4-7A3F-4B7C-9D55-2F0C8D6A9E11}
AppName=Photo X
AppVersion=0.1.0
AppPublisher=KS Technologies
DefaultDirName={autopf}\PhotoX
DefaultGroupName=Photo X
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ChangesAssociations=yes
OutputDir=out
OutputBaseFilename=PhotoX-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\PhotoX.exe
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Tasks]
Name: desktopicon; Description: "Desktop shortcut"
Name: assoc; Description: "Photo X file icons for PSD, PNG, JPG, WEBP, GIF, BMP, TIFF and PCRAFT"

[Files]
Source: "PhotoX\PhotoX.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "PhotoX\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "PhotoX\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion
Source: "PhotoX\NOTICE"; DestDir: "{app}"; Flags: ignoreversion
Source: "icons\*.ico"; DestDir: "{app}\icons"; Flags: ignoreversion

[Icons]
Name: "{group}\Photo X"; Filename: "{app}\PhotoX.exe"
Name: "{autodesktop}\Photo X"; Filename: "{app}\PhotoX.exe"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\PhotoX.psd"; ValueType: string; ValueName: ""; ValueData: "Photo X PSD File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.psd\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\psd.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.psd\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.psd\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.psd"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.png"; ValueType: string; ValueName: ""; ValueData: "Photo X PNG File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.png\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\png.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.png\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.png\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.png"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.jpg"; ValueType: string; ValueName: ""; ValueData: "Photo X JPG File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.jpg\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\jpg.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.jpg\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.jpg\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.jpg"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.jpeg"; ValueType: string; ValueName: ""; ValueData: "Photo X JPEG File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.jpeg\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\jpeg.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.jpeg\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.jpeg\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.jpeg"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.webp"; ValueType: string; ValueName: ""; ValueData: "Photo X WEBP File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.webp\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\webp.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.webp\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.webp\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.webp"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.gif"; ValueType: string; ValueName: ""; ValueData: "Photo X GIF File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.gif\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\gif.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.gif\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.gif\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.gif"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.bmp"; ValueType: string; ValueName: ""; ValueData: "Photo X BMP File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.bmp\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\bmp.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.bmp\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.bmp\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.bmp"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.tif"; ValueType: string; ValueName: ""; ValueData: "Photo X TIF File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.tif\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\tif.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.tif\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.tif\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.tif"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.tiff"; ValueType: string; ValueName: ""; ValueData: "Photo X TIFF File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.tiff\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\tiff.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.tiff\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.tiff\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.tiff"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.pcraft"; ValueType: string; ValueName: ""; ValueData: "Photo X PCRAFT File"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.pcraft\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\icons\pcraft.ico"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\PhotoX.pcraft\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PhotoX.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.pcraft\OpenWithProgids"; ValueType: string; ValueName: "PhotoX.pcraft"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.pcraft"; ValueType: string; ValueName: ""; ValueData: "PhotoX.pcraft"; Flags: uninsdeletevalue; Tasks: assoc

[Run]
Filename: "{app}\PhotoX.exe"; Description: "Launch Photo X"; Flags: nowait postinstall skipifsilent
