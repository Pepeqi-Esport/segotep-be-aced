; Segotep BeAced Windows installer (Inno Setup 7; also works with 6)
; Build: cargo release   (or .\scripts\build-installer.ps1)
; Expects the portable binary:
;   dist\segotep-be-aced-portable-{version}-x64.exe
; Installed process name stays segotep-be-aced.exe (shortcuts / taskkill / autostart).

#define MyAppName "Segotep BeAced"
#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif
#define MyAppPublisher "Segotep BeAced (community)"
#define MyAppExeName "segotep-be-aced.exe"
#define MyPortableName "segotep-be-aced-portable-" + MyAppVersion + "-x64.exe"
#define MySetupName "segotep-be-aced-setup-" + MyAppVersion + "-x64"

[Setup]
AppId={{A8F3C2E1-7B4D-4E9A-9C1F-2D6E8B0A5F47}
; x64 PCs only (x64compatible alone would also match Win11 ARM).
ArchitecturesAllowed=x64compatible and not arm64
ArchitecturesInstallIn64BitMode=x64compatible
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion} (x64)
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
; User picks the install folder on this page.
DisableDirPage=no
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename={#MySetupName}
SetupIconFile=app.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
MinVersion=10.0
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; Install as segotep-be-aced.exe.
Source: "..\dist\{#MyPortableName}"; DestDir: "{app}"; DestName: "{#MyAppExeName}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent runascurrentuser

[UninstallDelete]
; Runtime extracts (sensor-bridge + deps) and config live beside the exe.
Type: filesandordirs; Name: "{app}"

[Code]
function InitializeUninstall(): Boolean;
var
  ResultCode: Integer;
begin
  // Stop a running instance so files can be removed.
  Exec('taskkill.exe', '/F /IM {#MyAppExeName}', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec('taskkill.exe', '/F /IM sensor-bridge.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  // LHM kernel driver locks sensor-bridge.sys until unloaded.
  Exec('sc.exe', 'stop R0sensor-bridge', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec('sc.exe', 'delete R0sensor-bridge', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Result := True;
end;
