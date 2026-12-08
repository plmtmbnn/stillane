[Setup]
AppId=Stillane.Desktop
AppName=Stillane
AppVersion=0.1.0
DefaultDirName={localappdata}\Programs\Stillane
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
OutputDir=dist
OutputBaseFilename=Stillane-Setup-x64
Compression=lzma2
SolidCompression=yes
SetupIconFile=ui\stillane.ico
UninstallDisplayIcon={app}\stillane.exe

[Files]
Source: "target\release\stillane.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "GUIDE.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Stillane"; Filename: "{app}\stillane.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\stillane.exe"; Description: "Open Stillane"; Flags: nowait postinstall skipifsilent
