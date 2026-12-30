; RadioPyra installer for Windows (Inno Setup 6).
; Built by packaging\windows\build-release.ps1, which fills in the version
; and the folder with the files to install:
;   ISCC /DAppVersion=1.0.0 /DSourceDir=...\target\dist\RadioPyra radiopyra.iss

; PNG wizard pictures need 6.5.2; every official translation used below is in
; each release since 6.4.0
#if Ver < EncodeVer(6, 5, 2)
  #error This script needs Inno Setup 6.5.2 or newer
#endif

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
; file properties take numbers only: "1.0.0-beta.1" becomes 1.0.0 there
#if Pos("-", AppVersion) > 0
  #define NumericVersion Copy(AppVersion, 1, Pos("-", AppVersion) - 1)
#else
  #define NumericVersion AppVersion
#endif
#ifndef SourceDir
  #define SourceDir "..\..\target\dist\RadioPyra"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\target\dist"
#endif

[Setup]
; never change AppId: it ties updates and the uninstaller together
; (/DTestInstall: a separate program for trying out updates, which leaves
; the shortcuts, registry entries and the real RadioPyra alone)
#ifdef TestInstall
AppId=RadioPyraUpdateTest
#else
AppId={{B4B9796C-98CF-4E16-8E51-2C0171FFCD58}
#endif
AppName=RadioPyra
AppVersion={#AppVersion}
AppVerName=RadioPyra {#AppVersion}
AppPublisher=Jakub Górny i współtwórcy
AppPublisherURL=https://radiopyra.com
AppSupportURL=https://radiopyra.com
AppUpdatesURL=https://radiopyra.com
AppCopyright=© 2026 Jakub Górny i współtwórcy
VersionInfoVersion={#NumericVersion}
VersionInfoTextVersion={#AppVersion}
VersionInfoProductTextVersion={#AppVersion}
; one text for all languages (Windows shows it before Setup starts)
VersionInfoDescription=RadioPyra Setup
DefaultDirName={autopf}\RadioPyra
DefaultGroupName=RadioPyra
DisableProgramGroupPage=yes
; per-user install without admin rights by default; "for all users" on request
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
LicenseFile={#SourceDir}\LICENSE.txt
SetupIconFile=..\..\apps\radiopyra\radiopyra.ico
UninstallDisplayIcon={app}\radiopyra.exe
UninstallDisplayName=RadioPyra
WizardStyle=modern
; pyra pictures (assets/brand/make-installer-images.py), one per display scale
WizardImageFile=wizard-100.png,wizard-125.png,wizard-150.png,wizard-200.png
WizardSmallImageFile=wizard-small-100.png,wizard-small-125.png,wizard-small-150.png,wizard-small-200.png
WizardImageStretch=no
WizardImageBackColor=$040E34
DisableWelcomePage=no
#ifdef UninstallerDir
; signed releases: Setup unpacks and runs this file and leaves it behind as
; the uninstaller. The first run of ISCC makes it and stops, the second one,
; after it was signed, uses it (build-release.ps1).
SignedUninstaller=yes
SignedUninstallerDir={#UninstallerDir}
#endif
#ifdef TestInstall
Compression=zip/1
#else
Compression=lzma2/ultra64
#endif
SolidCompression=yes
LZMAUseSeparateProcess=yes
OutputDir={#OutputDir}
OutputBaseFilename=RadioPyra-{#AppVersion}-setup
; a running RadioPyra is closed for the update (PrepareToInstall below); one
; that was asked to update itself is started again afterwards ([Run])
CloseApplications=yes
RestartApplications=no
; the installer speaks the display language of Windows and never asks; see
; [Languages] for a language it does not have. A language remembered from an
; earlier version does not count: the first ones had only Polish and English.
LanguageDetectionMethod=uilanguage
ShowLanguageDialog=no
UsePreviousLanguage=no

[Languages]
; The names are the language codes of the program (/LANG=cs chooses one by
; hand). English comes first: Setup takes the first one when Windows speaks a
; language that is not here. Regional variants (de-AT, es-MX, pt-BR, nn-NO)
; find their language by themselves.
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "cs"; MessagesFile: "compiler:Languages\Czech.isl"
Name: "da"; MessagesFile: "compiler:Languages\Danish.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "nl"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "nb"; MessagesFile: "compiler:Languages\Norwegian.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "sk"; MessagesFile: "compiler:Languages\Slovak.isl"
Name: "sv"; MessagesFile: "compiler:Languages\Swedish.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
; not part of Inno Setup, so it is our own translation
Name: "zh"; MessagesFile: "languages\ChineseSimplified.isl"
; Setup keeps Simplified Chinese away from a Traditional Chinese Windows; the
; program shows it there too, hence the same texts under a second identifier
Name: "zh_Hant"; MessagesFile: "languages\ChineseSimplified.isl"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"

[LangOptions]
zh_Hant.LanguageID=$0404

[CustomMessages]
; shown by Windows when the mouse rests on a shortcut
en.ShortcutComment=Internet radio from all over the world - listen and record
cs.ShortcutComment=Internetové rádio z celého světa - poslouchejte a nahrávejte
da.ShortcutComment=Internetradio fra hele verden - lyt og optag
de.ShortcutComment=Internetradio aus aller Welt - hören und aufnehmen
es.ShortcutComment=Radio por internet de todo el mundo - escucha y graba
fr.ShortcutComment=Radios Internet du monde entier - écoutez et enregistrez
it.ShortcutComment=Radio Internet da tutto il mondo - ascolta e registra
nl.ShortcutComment=Internetradio uit de hele wereld - luisteren en opnemen
nb.ShortcutComment=Nettradio fra hele verden - lytt og ta opp
pl.ShortcutComment=Radio internetowe z całego świata - słuchaj i nagrywaj
pt.ShortcutComment=Rádio online de todo o mundo - ouvir e gravar
sk.ShortcutComment=Internetové rádio z celého sveta - počúvajte a nahrávajte
sv.ShortcutComment=Internetradio från hela världen - lyssna och spela in
ru.ShortcutComment=Интернет-радио со всего мира - слушайте и записывайте
ja.ShortcutComment=世界中のインターネットラジオを再生・録音
zh.ShortcutComment=收听并录制世界各地的网络电台
zh_Hant.ShortcutComment=收听并录制世界各地的网络电台
ko.ShortcutComment=전 세계 인터넷 라디오 듣기 및 녹음

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[InstallDelete]
; FFmpeg was in separate files up to 1.0.0-beta.3; now radiopyra.exe has it
Type: files; Name: "{app}\avcodec-63.dll"
Type: files; Name: "{app}\avformat-63.dll"
Type: files; Name: "{app}\avutil-61.dll"
Type: files; Name: "{app}\swresample-7.dll"

[Files]
Source: "{#SourceDir}\radiopyra.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs
#ifdef TestInstall
; the version a development build pretends to have (app_update.rs)
Source: "{#SourceDir}\version.txt"; DestDir: "{app}"; Flags: ignoreversion
#endif

#ifndef TestInstall
[Icons]
; AppUserModelID: the ID the program gives itself (apps/radiopyra/src/appid.rs)
Name: "{autoprograms}\RadioPyra"; Filename: "{app}\radiopyra.exe"; Comment: "{cm:ShortcutComment}"; AppUserModelID: "RadioPyra"
Name: "{autodesktop}\RadioPyra"; Filename: "{app}\radiopyra.exe"; Comment: "{cm:ShortcutComment}"; Tasks: desktopicon
#endif

[Run]
Filename: "{app}\radiopyra.exe"; Description: "{cm:LaunchProgram,RadioPyra}"; Flags: nowait postinstall skipifsilent
; the one-click update runs this installer with /SILENT /UPDATE=1
; (apps/radiopyra/src/updater.rs)
Filename: "{app}\radiopyra.exe"; Flags: nowait runasoriginaluser; Check: StartedByUpdate

[UninstallRun]
; close the program before its files are removed
Filename: "{app}\radiopyra.exe"; Parameters: "--quit"; Flags: runhidden skipifdoesntexist; RunOnceId: "QuitRadioPyra"

#ifndef TestInstall
[Registry]
; name and icon of the program for the system's media panel, written by the
; program itself (appid.rs); removed together with the program
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\RadioPyra"; Flags: uninsdeletekey dontcreatekey
#endif

[UninstallDelete]
; settings, favourites and the station database stay in %APPDATA%\RadioPyra
Type: files; Name: "{app}\portable.txt"

[Code]
// Pyra colours: cream background, brown text (Inno colours are $BBGGRR).
const
  Cream = $E4F6FF;
  Brown = $05154F;
  Rust = $1850A0;

function StartedByUpdate: Boolean;
begin
  Result := ExpandConstant('{param:update|0}') = '1';
end;

// A running program cannot be opened for writing.
function CanReplace(const FileName: String): Boolean;
var
  Stream: TFileStream;
begin
  Result := False;
  try
    Stream := TFileStream.Create(FileName, fmOpenReadWrite or fmShareExclusive);
    Stream.Free;
    Result := True;
  except
  end;
end;

// Ask a running RadioPyra to quit (it finishes a recording and saves its
// settings) and wait for it, at most 15 seconds. If it is still there after
// that, Setup's own "close applications" takes over.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Exe: String;
  I, Code: Integer;
begin
  Result := '';
  Exe := ExpandConstant('{app}\radiopyra.exe');
  if not FileExists(Exe) or CanReplace(Exe) then
    Exit;
  Exec(Exe, '--quit', '', SW_HIDE, ewNoWait, Code);
  for I := 1 to 75 do
  begin
    Sleep(200);
    if CanReplace(Exe) then
      Exit;
  end;
end;

procedure InitializeWizard;
begin
  WizardForm.MainPanel.Color := Cream;
  WizardForm.PageNameLabel.Font.Color := Brown;
  WizardForm.PageDescriptionLabel.Font.Color := Rust;
  WizardForm.WelcomePage.Color := Cream;
  WizardForm.FinishedPage.Color := Cream;
  WizardForm.WelcomeLabel1.Font.Color := Brown;
  WizardForm.WelcomeLabel2.Font.Color := Brown;
  WizardForm.FinishedHeadingLabel.Font.Color := Brown;
  WizardForm.FinishedLabel.Font.Color := Brown;
end;
