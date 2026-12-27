; Built by .github/workflows/release.yml:  ISCC /DVersion=x.y.z installer\qallap.iss
; It never touches %APPDATA%\qallap, where the user's files are.
#ifndef Version
  #define Version "0.0.0"
#endif

[Setup]
AppId={{8E5C3B1A-6F0D-4C7E-9B2A-4D1F7A0C9E53}
AppName=Qallap
AppVersion={#Version}
AppPublisher=Qallap contributors
DefaultDirName={autopf}\Qallap
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.14393
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=qallap-{#Version}-setup
Compression=lzma2
SolidCompression=yes
; No AppMutex: it would stop Setup and ask the person to close the program,
; which [Code] does for them. This stays for copies in other sign-ins.
CloseApplications=yes
UninstallDisplayIcon={app}\qallap.exe
SetupIconFile=..\crates\win\assets\qallap.ico
VersionInfoVersion={#Version}
VersionInfoProductName=Qallap

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
#if FileExists(CompilerPath + "Languages\Arabic.isl")
Name: "arabic"; MessagesFile: "compiler:Languages\Arabic.isl"
#endif

[CustomMessages]
english.StartWithWindows=Start Qallap with Windows
#if FileExists(CompilerPath + "Languages\Arabic.isl")
arabic.StartWithWindows=تشغيل قلّاب مع ويندوز
#endif

[Tasks]
; Ticked on a first install. An upgrade leaves what the person chose.
Name: "startup"; Description: "{cm:StartWithWindows}"; Flags: checkedonce

[InstallDelete]
; What 0.1.0 left under the old name. Its "Start with Windows" value stays for
; the program to move to the new name.
Type: files; Name: "{app}\qallab.exe"
Type: files; Name: "{autoprograms}\Qallab.lnk"

[Files]
Source: "..\target\release\qallap.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\suggestions\common.txt"; DestDir: "{app}\suggestions"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Qallap"; Filename: "{app}\qallap.exe"

[Registry]
; The program writes this itself when "Start with Windows" is ticked.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Qallap"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""Qallab block"""; Flags: runhidden
; Block all outbound traffic from the program, whatever it might try.
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""Qallap block"""; Flags: runhidden
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""Qallap block"" dir=out action=block program=""{app}\qallap.exe"" enable=yes"; Flags: runhidden
Filename: "{app}\qallap.exe"; Parameters: "--start-with-windows"; Flags: runhidden runasoriginaluser; Tasks: startup
Filename: "{app}\qallap.exe"; Description: "{cm:LaunchProgram,Qallap}"; Flags: nowait postinstall skipifsilent runasoriginaluser
; A silent upgrade starts again what it closed. Through Explorer, so that it
; does not run with the installer's administrator rights.
Filename: "{win}\explorer.exe"; Parameters: """{app}\qallap.exe"""; Flags: nowait skipifnotsilent; Check: ClosedTheProgram

[UninstallRun]
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""Qallap block"""; Flags: runhidden; RunOnceId: "RemoveRule"

[Code]
const
  WM_CLOSE_WINDOW = $0010;
  Running = 'Local\Qallap,Local\Qallab';

var
  Closed: Boolean;

function ClosedTheProgram: Boolean;
begin
  Result := Closed;
end;

// Asks a window of the running program to close, as Exit in its menu does.
procedure AskToClose(const ClassName: String);
var
  Window: HWND;
begin
  Window := FindWindowByClassName(ClassName);
  if Window <> 0 then
    PostMessage(Window, WM_CLOSE_WINDOW, 0, 0);
end;

// Ends it if it has not gone in five seconds. The second name is 0.1.0's.
procedure CloseTheProgram;
var
  Tries, Code: Integer;
begin
  if not CheckForMutexes(Running) then
    exit;
  Closed := True;
  AskToClose('QallapTray');
  AskToClose('QallabTray');
  Tries := 0;
  while CheckForMutexes(Running) and (Tries < 50) do
  begin
    Sleep(100);
    Tries := Tries + 1;
  end;
  if CheckForMutexes(Running) then
  begin
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/f /im qallap.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/f /im qallab.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CloseTheProgram;
  Result := '';
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  // Before Uninstall looks whether the program runs: an upgrade from 0.7.0 or
  // earlier leaves that check recorded, and it would stop Uninstall.
  if Step = usAppMutexCheck then
    CloseTheProgram;
end;
