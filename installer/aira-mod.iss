; Inno Setup script for Aira mod.
; Build: cargo build --release, then
;   iscc installer\aira-mod.iss
; Output: installer\Output\aira-mod-setup-<version>.exe
; ARM64: cargo build --release --target aarch64-pc-windows-msvc, then
;   iscc /DArm64 installer\aira-mod.iss  ->  aira-mod-setup-<version>-arm64.exe

#define AppName "Aira mod"
; A nightly build passes its own: iscc /DAppVersion=0.2.34-nightly.20261110
#ifndef AppVersion
  #define AppVersion "0.5.1"
#endif
#define AppExe "aira-mod.exe"
#ifdef Arm64
  #define Arch "arm64"
  #define Suffix "-arm64"
  #define BinDir "..\target\aarch64-pc-windows-msvc\release"
#else
  #define Arch "x64compatible"
  #define Suffix ""
  #define BinDir "..\target\release"
#endif

[Setup]
AppId={{A15CDAB4-9303-49E5-B0CA-F58CF1A7E64F}
AppName={#AppName}
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}
VersionInfoProductName={#AppName}
AppPublisher=Aira mod
AppPublisherURL=https://github.com/13felixlopez/Aerimod
AppUpdatesURL=https://github.com/13felixlopez/Aerimod/releases
LicenseFile=..\LICENSE
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
; Not the folder of an install from before the rename: RemoveOldShortcuts empties that one.
UsePreviousGroup=no
; Per-user install by default (no UAC prompt); the user can pick all-users instead.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed={#Arch}
ArchitecturesInstallIn64BitMode={#Arch}
MinVersion=10.0
OutputBaseFilename=aira-mod-setup-{#AppVersion}{#Suffix}
Compression=lzma2/ultra
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\assets\icon\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

#ifdef Arm64
[Messages]
; Setup shows this when the processor isn't allowed, and on ARM64 that only happens on an
; Intel or AMD PC, where the default "doesn't support this version of Windows" misleads (#117).
WindowsVersionNotSupported=This is the Aira mod installer for Windows on ARM PCs, and this PC has an Intel or AMD processor.%n%nDownload aira-mod-setup-{#AppVersion}.exe instead, the one without -arm64 in its name.
#endif

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#BinDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
; Settings › App icon's icons, where every user can read them, for the shortcuts below.
Source: "..\assets\icon\variants\*.ico"; DestDir: "{app}\icons"; Flags: ignoreversion

[Icons]
; With the app icon picked in Settings, so an update doesn't put the classic one back.
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{code:ShortcutIcon}"
Name: "{group}\Uninstall {#AppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{code:ShortcutIcon}"; Tasks: desktopicon

[Registry]
; Register aira-mod:// links for this installation.
Root: HKA; Subkey: "Software\Classes\aira-mod"; ValueType: string; ValueName: ""; ValueData: "URL:aira-mod Protocol"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\aira-mod"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\aira-mod\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"",0"
Root: HKA; Subkey: "Software\Classes\aira-mod\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
; Settings › General › Open when you sign in writes this value; it goes with the app.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "aira-mod"; Flags: uninsdeletevalue dontcreatekey

[UninstallDelete]
; The app's own Start menu shortcut on an all-users install, for a custom app icon, by its
; name now and from before the rename.
Type: files; Name: "{userprograms}\{#AppName}\{#AppName}.lnk"
Type: files; Name: "{userprograms}\{#AppName}\aira-mod.lnk"
Type: dirifempty; Name: "{userprograms}\{#AppName}"
Type: files; Name: "{userprograms}\aira-mod\aira-mod.lnk"
Type: dirifempty; Name: "{userprograms}\aira-mod"

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[Code]
const
  // Settings › App icon's icons but Classic, as named in appicon.rs (a test checks).
  IconVariants = ',official,smilering,gear,wave,vinyl,lyrics,duet,kawarp,fluent,';

// The icon for the app's shortcuts: the one picked in Settings › App icon (the app saves its
// name in its data folder) when it's one of IconVariants and in {app}\icons, else the exe's
// own, the classic one. The app points its shortcuts at the same file (appicon.rs).
function ShortcutIcon(Param: String): String;
var
  Saved: AnsiString;
  Id, Ico: String;
begin
  Result := ExpandConstant('{app}\{#AppExe}');
  if not LoadStringFromFile(ExpandConstant('{userappdata}\aira-mod\data\app_icon'), Saved) then
    Exit;
  Id := Trim(String(Saved));
  // Only a name from the list: never a path, nor an icon an older version left behind.
  if (Id = '') or (Pos(',', Id) > 0) or (Pos(',' + Id + ',', IconVariants) = 0) then
    Exit;
  Ico := ExpandConstant('{app}\icons\') + Id + '.ico';
  if FileExists(Ico) then
    Result := Ico;
end;

// Removes the link scheme the app registered for this user at launch, if it still opens this
// install's exe: a per-user install beside this one has the same key.
procedure RemoveUserScheme(Scheme: String);
var
  Key, Command: String;
begin
  Key := 'Software\Classes\' + Scheme;
  if RegQueryStringValue(HKCU, Key + '\shell\open\command', '', Command)
    and (CompareText(Command, ExpandConstant('"{app}\{#AppExe}" "%1"')) = 0) then
    RegDeleteKeyIncludingSubkeys(HKCU, Key);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  // A per-user install's own keys are those in [Registry], which go with it.
  if (CurUninstallStep <> usPostUninstall) or not IsAdminInstallMode then
    Exit;
  RemoveUserScheme('aira-mod');
end;
