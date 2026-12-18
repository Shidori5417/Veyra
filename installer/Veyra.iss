[Setup]
AppId=Veyra.Shidori5417
AppName=Veyra
AppVersion=0.1.0-alpha.1
DefaultDirName={localappdata}\Programs\Veyra
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Veyra-Setup-x64
UninstallDisplayIcon={app}\veyra.exe
Compression=lzma2
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"
[Tasks]
Name: "startup"; Description: "{cm:StartWithWindows}"; Flags: unchecked
[CustomMessages]
english.StartWithWindows=Launch Veyra when I sign in
turkish.StartWithWindows=Oturum açtığımda Veyra'yı başlat
[Files]
Source: "..\target\release\veyra.exe"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{userprograms}\Veyra"; Filename: "{app}\veyra.exe"
Name: "{userstartup}\Veyra"; Filename: "{app}\veyra.exe"; Tasks: startup
[UninstallDelete]
Type: files; Name: "{localappdata}\Veyra\settings.json"
Type: dirifempty; Name: "{localappdata}\Veyra"
