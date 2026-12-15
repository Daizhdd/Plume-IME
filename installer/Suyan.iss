#define AppName "轻羽输入法"
#ifndef Version
#error Pass Version via scripts/build.ps1
#endif
; Applications retain a loaded TIP until exit. Bind new sessions to the
; updated files without interrupting old sessions or waiting for a reboot.
#define Tip64 "plume_tsf-" + Version + ".dll"
#define Tip32 "plume_tsf32-" + Version + ".dll"
[Setup]
AppId={{D05828A9-2B99-48EE-A7F1-A52ACB2D6A8B}
AppName={#AppName}
AppVersion={#Version}
VersionInfoVersion={#Version}.0
VersionInfoProductName={#AppName}
AppPublisher=Plume IME
DefaultDirName={autopf}\SuyanIME
DefaultGroupName={#AppName}
UsePreviousGroup=no
DisableProgramGroupPage=yes
DisableDirPage=yes
UsePreviousAppDir=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
PrivilegesRequired=admin
SetupIconFile=..\resources\icons\suyan.ico
OutputDir=..\dist
OutputBaseFilename=Plume-IME-Setup
Compression=lzma2/normal
SolidCompression=yes
CloseApplications=no
RestartApplications=no
UninstallDisplayIcon={app}\{#Tip64}
WizardStyle=modern
[Languages]
Name: "zhcn"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"
[Files]
Source: "..\scripts\update.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\build\suyan-server.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\build\suyan-playground.exe"; DestDir: "{app}"; DestName: "plume-playground.exe"; Flags: ignoreversion
Source: "..\build\suyan-settings.exe"; DestDir: "{app}"; DestName: "plume-settings.exe"; Flags: ignoreversion
Source: "..\target\release\lyshen-profile.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\build\rime.dll"; DestDir: "{app}"; Flags: comparetimestamp
Source: "..\build\rime_dict_manager.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\build\data\build\*"; DestDir: "{app}\data\build"; Flags: ignoreversion
#ifdef WithModel
Source: "..\build\data\wanxiang-lts-zh-hans.gram"; DestDir: "{app}\data"; Flags: ignoreversion
#endif
Source: "..\build\notices\*"; DestDir: "{app}\notices"; Flags: ignoreversion
Source: "..\build\suyan_tsf32.dll"; DestDir: "{app}"; DestName: "{#Tip32}"; Flags: 32bit regserver comparetimestamp restartreplace uninsrestartdelete
Source: "..\build\suyan_tsf.dll"; DestDir: "{app}"; DestName: "{#Tip64}"; Flags: 64bit regserver comparetimestamp restartreplace uninsrestartdelete
[InstallDelete]
Type: files; Name: "{commonprograms}\素言拼音\素言拼音设置.lnk"
Type: files; Name: "{commonprograms}\素言拼音\拼音试打.lnk"
Type: dirifempty; Name: "{commonprograms}\素言拼音"
Type: files; Name: "{commonprograms}\lyshen拼音\lyshen拼音设置.lnk"
Type: files; Name: "{commonprograms}\lyshen拼音\lyshen拼音试打.lnk"
Type: dirifempty; Name: "{commonprograms}\lyshen拼音"
Type: files; Name: "{app}\lyshen-settings.exe"
Type: files; Name: "{app}\lyshen-playground.exe"

[Icons]
Name: "{group}\{#AppName}设置"; Filename: "{app}\plume-settings.exe"; IconFilename: "{app}\{#Tip64}"
Name: "{group}\{#AppName}试打"; Filename: "{app}\plume-playground.exe"; IconFilename: "{app}\{#Tip64}"

[Run]
Filename: "{app}\suyan-server.exe"; Flags: nowait runasoriginaluser
[UninstallRun]
Filename: "{app}\suyan-server.exe"; Parameters: "--stop"; Flags: runhidden waituntilterminated skipifdoesntexist; RunOnceId: "StopSuyan"
[Code]
const
  LyshenTip = '0x0804:{31B6E4A0-D18B-4BE2-B733-5184EE1D1023}{172278D3-0255-4478-83F5-4784389D1FD4}';
  LegacyTip = '0x0804:{75EEAC31-8642-4CD0-9501-A893207F1174}{CE6350C9-9F90-43FB-B7CB-65374B87D392}';
var
  ServerGate: THandle;

function CreateMutexW(Attributes: NativeUInt; Owner: Boolean; Name: String): THandle;
  external 'CreateMutexW@kernel32.dll stdcall';
function CloseHandle(Handle: THandle): Boolean;
  external 'CloseHandle@kernel32.dll stdcall';
procedure ReleaseServerGate;
begin
  if ServerGate <> 0 then begin
    CloseHandle(ServerGate);
    ServerGate := 0;
  end;
end;

function InstallLayoutOrTip(Tip: String; Flags: LongWord): Boolean;
  external 'InstallLayoutOrTip@{sys}\input.dll stdcall';

procedure RetireTip(Is64: Boolean; Name: String);
var
  FileName: String;
begin
  FileName := ExpandConstant('{app}\') + Name + '-0.1.2.dll';
  if not FileExists(FileName) then
    FileName := ExpandConstant('{app}\') + Name + '.dll';
  if FileExists(FileName) then
    if not UnregisterServer(Is64, FileName, False) then
      Log('Previous text service registration could not be removed: ' + Name);
end;

procedure CurStepChanged(Step: TSetupStep);
var
  Code: Integer;
begin
  if Step <> ssPostInstall then Exit;
  ReleaseServerGate;
  if not InstallLayoutOrTip(LyshenTip, 0) then
    RaiseException('无法将轻羽输入法添加到当前用户的键盘列表。');
  if RegKeyExists(HKLM64, 'Software\Classes\CLSID\{75EEAC31-8642-4CD0-9501-A893207F1174}\InprocServer32') then begin
    { A new identity bypasses cached factories in Explorer and existing applications. }
    if not ExecAsOriginalUser(ExpandConstant('{app}\lyshen-profile.exe'), '--migrate', '', SW_HIDE, ewWaitUntilTerminated, Code) or (Code <> 0) then
      Log('The input method may need to be reselected.');
    if InstallLayoutOrTip(LegacyTip, 1) then begin
      RetireTip(False, 'suyan_tsf32');
      RetireTip(True, 'suyan_tsf');
    end else Log('The former input profile is still enabled.');
  end;
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if Step = usUninstall then
    if not InstallLayoutOrTip(LyshenTip, 1) then
      Log('lyshen profile was not active.');
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  { Old TSF clients start the server on focus. Hold its singleton name until
    all binaries and the matching spelling tables have been installed. }
  if ServerGate = 0 then ServerGate := CreateMutexW(0, False, 'Local\SuyanIME.Server.1');
  if FileExists(ExpandConstant('{app}\suyan-server.exe')) then begin
    Exec(ExpandConstant('{app}\suyan-server.exe'), '--stop', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Sleep(1000);
  end;
end;

procedure DeinitializeSetup;
begin
  ReleaseServerGate;
end;


