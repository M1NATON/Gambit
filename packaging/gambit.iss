[Setup]
AppId=GambitChess.M1NATON
AppName=Gambit
AppVersion=0.4.1
DefaultDirName={localappdata}\Programs\Gambit
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Gambit-Windows-x64-Setup
SetupIconFile=..\gambit.ico
UninstallDisplayIcon={app}\Gambit.exe
WizardStyle=modern
Compression=lzma2/fast
SolidCompression=yes
[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
[Files]
Source: "..\dist\Gambit\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion
[Icons]
Name: "{autoprograms}\Gambit"; Filename: "{app}\Gambit.exe"
Name: "{autodesktop}\Gambit"; Filename: "{app}\Gambit.exe"; Tasks: desktopicon
[Run]
Filename: "{app}\Gambit.exe"; Description: "{cm:LaunchProgram,Gambit}"; Flags: postinstall nowait skipifsilent
