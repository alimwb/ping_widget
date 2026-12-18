; Inno Setup Script for Ping Widget (Per-User Installer — No Admin Required)

#ifndef AppVersion
  #define AppVersion "0.4.6"
#endif
#ifndef SourceExe
  #define SourceExe "..\target\release\ping_widget.exe"
#endif

[Setup]
AppId={{8E2C1B4A-5F9D-4C2B-9A7E-31D4E5F8A901}
AppName=Ping Widget
AppVersion={#AppVersion}
AppPublisher=alimwb
AppPublisherURL=https://github.com/alimwb/ping_widget
AppSupportURL=https://github.com/alimwb/ping_widget/issues
DefaultDirName={localappdata}\Programs\PingWidget
DefaultGroupName=Ping Widget
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\ping_widget.exe
OutputDir=..\dist
OutputBaseFilename=ping-widget-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "startup"; Description: "Start Ping Widget automatically when Windows starts"; GroupDescription: "Startup:"
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Ping Widget\Ping Widget"; Filename: "{app}\ping_widget.exe"
Name: "{autoprograms}\Ping Widget\Uninstall Ping Widget"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Ping Widget"; Filename: "{app}\ping_widget.exe"; Tasks: desktopicon

[Registry]
; Matches the exact registry value toggled by Ping Widget's in-app "Startup: ON/OFF" control
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "RustPingMonitor"; ValueData: """{app}\ping_widget.exe"""; Tasks: startup; Flags: uninsdeletevalue

[Run]
Filename: "{app}\ping_widget.exe"; Description: "Launch Ping Widget now"; Flags: nowait postinstall skipifsilent
Filename: "{app}\ping_widget.exe"; Flags: nowait skipifnotsilent
