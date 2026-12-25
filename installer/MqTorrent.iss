; MqTorrent Windows Installer Script (Inno Setup 6)

#define MyAppName "MqTorrent"
#ifndef MyAppVersion
  #define MyAppVersion "1.0.2"
#endif
#define MyAppExeName "MqTorrent.exe"

[Setup]
AppId={{D7A41E92-3C85-4F10-8B29-5E14A0C7F238}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppName}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=MqTorrent-{#MyAppVersion}-Setup
SetupIconFile=..\assets\icon.ico
LicenseFile=..\LICENSE
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
ChangesAssociations=yes

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
russian.TaskDesktop=Создать ярлык на рабочем столе
english.TaskDesktop=Create a desktop shortcut
russian.TaskAssoc=Назначить обработчиком .torrent-файлов и magnet-ссылок
english.TaskAssoc=Associate .torrent files and magnet: links
russian.TaskAutostart=Запускать MqTorrent при входе в Windows
english.TaskAutostart=Launch MqTorrent at Windows sign-in
russian.LaunchApp=Запустить MqTorrent
english.LaunchApp=Launch MqTorrent

[Tasks]
Name: "desktopicon"; Description: "{cm:TaskDesktop}"
Name: "assoc"; Description: "{cm:TaskAssoc}"
Name: "autostart"; Description: "{cm:TaskAutostart}"; Flags: unchecked

[Files]
Source: "..\target\release\MqTorrent.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD-PARTY-LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
; magnet: protocol handler (HKCU) — shared key, cleaned conditionally in [Code] on uninstall
Root: HKCU; Subkey: "Software\Classes\magnet"; ValueType: string; ValueName: ""; ValueData: "URL:Magnet Protocol (MqTorrent)"; Tasks: assoc
Root: HKCU; Subkey: "Software\Classes\magnet"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""; Tasks: assoc
Root: HKCU; Subkey: "Software\Classes\magnet\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: assoc
Root: HKCU; Subkey: "Software\Classes\magnet\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: assoc

; .torrent file association (HKCU) — shared .torrent key cleaned conditionally in [Code] on uninstall
Root: HKCU; Subkey: "Software\Classes\.torrent"; ValueType: string; ValueName: ""; ValueData: "MqTorrent.Torrent"; Tasks: assoc
Root: HKCU; Subkey: "Software\Classes\MqTorrent.Torrent"; ValueType: string; ValueName: ""; ValueData: "BitTorrent File (MqTorrent)"; Flags: uninsdeletekey; Tasks: assoc
Root: HKCU; Subkey: "Software\Classes\MqTorrent.Torrent\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: assoc
Root: HKCU; Subkey: "Software\Classes\MqTorrent.Torrent\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: assoc

; Windows startup (HKCU)
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "MqTorrent"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchApp}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Val: String;
begin
  if CurUninstallStep = usUninstall then
  begin
    // Only clear the default value of shared .torrent so OpenWithProgids / OpenWithList of other apps stay intact
    if RegQueryStringValue(HKCU, 'Software\Classes\.torrent', '', Val) then
    begin
      if CompareText(Val, 'MqTorrent.Torrent') = 0 then
        RegDeleteValue(HKCU, 'Software\Classes\.torrent', '');
    end;

    // Always clean up MqTorrent's own ProgID even if associations were enabled later from app settings
    if RegKeyExists(HKCU, 'Software\Classes\MqTorrent.Torrent') then
      RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\MqTorrent.Torrent');

    // Only remove shared magnet: protocol handler if it still invokes MqTorrent
    if RegQueryStringValue(HKCU, 'Software\Classes\magnet\shell\open\command', '', Val) then
    begin
      if Pos('mqtorrent', LowerCase(Val)) > 0 then
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\magnet');
    end;

    // Clean up Windows autostart entry even if it was enabled later inside MqTorrent Settings
    if RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'MqTorrent', Val) then
    begin
      if Pos('mqtorrent', LowerCase(Val)) > 0 then
        RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'MqTorrent');
    end;
  end;
end;
