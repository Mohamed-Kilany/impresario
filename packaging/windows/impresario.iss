; Impresario per-user Windows installer (Inno Setup 6).
;
; The release workflow stages the same-SHA CI artifacts into `payload\` in the
; home layout and compiles this script. The installer extracts under
; %USERPROFILE%\.impresario, then runs `impresario install` to update PATH and
; start the persistent web console on port 55555 (falling back to the next free
; port when it is busy). Logon autostart is an unchecked opt-in task: it is only
; installed after explicit consent. The post-install step is run from [Code]
; so its exit code is checked and a failed web-console start is reported.

#ifndef AppVersion
#define AppVersion "1.0.0"
#endif

[Setup]
AppId={{8E7D5B6A-4C3F-4E2A-9B1D-2F6A7C8D9E10}
AppName=Impresario
AppVersion={#AppVersion}
AppPublisher=Impresario
DefaultDirName={%USERPROFILE}\.impresario
DisableDirPage=yes
DefaultGroupName=Impresario
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\..\dist
OutputBaseFilename=impresario-setup-windows-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayName=Impresario
UninstallDisplayIcon={app}\bin\impresario.exe
VersionInfoVersion={#AppVersion}
VersionInfoProductName=Impresario

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut for the Impresario console"; GroupDescription: "Additional icons:"; Flags: unchecked
Name: "autostart"; Description: "Start the Impresario web console automatically when I sign in"; GroupDescription: "Startup:"; Flags: unchecked

[Files]
Source: "..\..\payload\*"; DestDir: "{app}"; Flags: recursesubdirs createallsubdirs ignoreversion

[Icons]
Name: "{group}\Impresario Console"; Filename: "{app}\bin\impresario.exe"; Parameters: "web-service open"; WorkingDir: "{app}"; Comment: "Open the Impresario web console"
Name: "{group}\Uninstall Impresario"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Impresario Console"; Filename: "{app}\bin\impresario.exe"; Parameters: "web-service open"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\bin\impresario.exe"; Parameters: "web-service open"; WorkingDir: "{app}"; Description: "Open the Impresario web console"; Flags: postinstall shellexec nowait skipifsilent

[UninstallRun]
Filename: "{app}\bin\impresario.exe"; Parameters: "web-service autostart disable"; WorkingDir: "{app}"; Flags: runhidden waituntilterminated; RunOnceId: "ImpresarioAutostart"
Filename: "{app}\bin\impresario.exe"; Parameters: "web-service stop"; WorkingDir: "{app}"; Flags: runhidden waituntilterminated; RunOnceId: "ImpresarioStop"

[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var
  ResultCode: Integer;
  Params: String;
begin
  if CurStep = ssPostInstall then
  begin
    Params := 'install --port 55555 --no-launchers';
    if WizardIsTaskSelected('autostart') then
      Params := Params + ' --autostart';
    if not Exec(ExpandConstant('{app}\bin\impresario.exe'), Params,
        ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, ResultCode) then
      MsgBox('Impresario could not run its post-install setup. Open a terminal and run `impresario install` from ' +
        ExpandConstant('{app}') + '.', mbError, MB_OK)
    else if ResultCode <> 0 then
      MsgBox('Impresario was installed, but the persistent web console could not be started (exit code ' +
        IntToStr(ResultCode) + '). You can start it later with `impresario web-service start`.', mbError, MB_OK);
  end;
end;
