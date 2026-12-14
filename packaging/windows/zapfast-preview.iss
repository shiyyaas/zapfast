; Install the fork's preview alongside the upstream MSI.
#ifndef Version
  #error Version is required
#endif
#ifndef Binary
  #error Binary is required
#endif
#ifndef OutputDir
  #error OutputDir is required
#endif

[Setup]
AppId={{ED43C44F-9E0A-4F52-A667-80C7ACD027DB}
AppName=ZapFast Preview
AppVersion={#Version}
DefaultDirName={localappdata}\Programs\ZapFast Preview
DefaultGroupName=ZapFast Preview
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
LicenseFile=..\..\LICENSE
OutputDir={#OutputDir}
#ifdef SignedPreview
OutputBaseFilename=zapfast-v{#Version}-x86_64-pc-windows-msvc-setup
#else
OutputBaseFilename=zapfast-windows-x64-setup
#endif
SetupIconFile=zapfast.ico
UninstallDisplayIcon={app}\zapfast.exe
CloseApplications=yes
RestartApplications=no

[Files]
Source: "{#Binary}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\THIRD-PARTY-NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
#ifdef SignedPreview
Source: "zapfast-installer.txt"; DestDir: "{app}"; Flags: ignoreversion
#endif

[Icons]
Name: "{autoprograms}\ZapFast Preview"; Filename: "{app}\zapfast.exe"
