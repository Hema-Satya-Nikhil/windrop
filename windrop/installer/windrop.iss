; Windrop setup (Inno Setup 6). Built by scripts\build-installer.ps1 from build\stage.
; One exe installs everything: the client and service (self-contained, no .NET
; needed), the user-mode radios, awdld + Wintun, the native Rust AirDrop engine
; (Windrop-airdrop.exe), native Rust protocol workers, the register-proxy
; driver, TAP-Windows, firewall rules and the service.
#define AppVersion "3.6.7"

[Setup]
AppId={{6C1F2E7A-4B8E-4E57-9C61-5E2B1D0A9F31}
AppName=Windrop
AppVersion={#AppVersion}
AppPublisher=Windrop project
DefaultDirName={autopf}\Windrop
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
#ifdef WpfRollback
OutputBaseFilename=rollback-wpf-{#AppVersion}-setup
#else
OutputBaseFilename=Windrop-{#AppVersion}-setup
#endif
OutputDir=..\build
SolidCompression=yes
WizardStyle=modern
SetupIconFile=../app/assets/Windrop.ico
UninstallDisplayIcon={app}\Windrop.exe
CloseApplications=yes
; [Run] starts the new version in the chosen mode; do not let Setup restart
; the old copy separately (it would not know the chosen mode).
RestartApplications=no

[Languages]
Name: "zh"; MessagesFile: "ChineseSimplified.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "zht"; MessagesFile: "ChineseTraditional.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "uk"; MessagesFile: "compiler:Languages\Ukrainian.isl"

[CustomMessages]
Mcp=AI assistant (MCP)
zh.Mcp=AI åŠ©æ (MCP)
zht.Mcp=AI åŠ©æ (MCP)
ServiceDisabled=Windrop was updated. AirDrop is paused because its Windows service is disabled.%n%nTo use it again, set Windrop AirDrop to Automatic and start it in Windows Services.
zh.ServiceDisabled=Windrop å·²æ´æ°ã€Windows æœåŠ¡ä»å¤äºŽç¦ç¨çŠ¶æ€ï¼ŒAirDrop æšåœä½¿ç¨ã€%n%nå¦éœ€æ¢å¤ï¼Œè¯·åœ¨ Windowsã€ŒæœåŠ¡ã€ä¸­æŠŠ Windrop AirDrop çšå¯åŠ¨ç±»åžæ¹ä¸ºã€ŒèªåŠ¨ã€å¹¶å¯åŠ¨ã€
zht.ServiceDisabled=Windrop å·²æ´æ°ã€Windows æœå™ä»è™æ¼åœç¨ç€æï¼ŒAirDrop æš«åœä½¿ç¨ã€%n%nå¦éœ€æ¢å¾©ï¼Œè«åœ¨ Windowsã€Œæœå™ã€ä¸­æŠŠ Windrop AirDrop çšåŸåé¡žåžæ¹çºã€Œèªåã€ä¸¦åŸåã€
zh.Installing=æ­£åœ¨å®è£é©±åŠ¨ã€TAP ç½å¡ã€é˜²ç«å¢™è§åˆ™åŒ Windrop æœåŠ¡ï¼ˆçº¦éœ€ 1 åˆéŸï¼â€¦
en.Installing=Installing the driver, TAP adapter, firewall rules and the Windrop service (about a minute)â€¦
zh.Failed=Windrop çšç³»ç»Ÿç»ä»¶æ²¡æœè£å¥½ï¼š%n%n%1%n%nå®Œæ´æ¥å¿ï¼š%2
en.Failed=Windrop's system parts did not install:%n%n%1%n%nFull log: %2
zh.StartNow=å¯åŠ¨ Windrop
en.StartNow=Start Windrop
zh.Desktop=åˆå»ºæ¡Œé¢å¿«æ·æ¹å¼
en.Desktop=Create a desktop shortcut
zh.ClashEgress=TUN æ¨¡å¼ä¸èªåŠ¨é€æ© Clash åºç«™ç½å¡ï¼ˆéœ€è¦æ¶å¯ç¨ï¼
en.ClashEgress=Follow Windrop Wi-Fi in Clash clients (optional for TUN)
zht.Installing=æ­£åœ¨å®è£é©åç¨å¼ã€TAP ç¶²è·¯ä»é¢ã€é˜²ç«çè¦ååŠ Windrop æœå™ï¼ˆç´éœ€ 1 åˆé˜ï¼â€¦
zht.Failed=ç¡æ³å®è£ Windrop çšç³»çµ±åƒä»¶ï¼š%n%n%1%n%nå®Œæ´è¨˜éŒï¼š%2
zht.StartNow=åŸå Windrop
zht.Desktop=å»ºç«æ¡Œé¢æ·å¾
zht.ClashEgress=TUN æ¨¡å¼ä¸èªåé¸æ Clash åºç«™ç¶²è·¯ä»é¢ï¼ˆéœ€è¦æ™åŸç¨ï¼
fr.Installing=Installation du pilote, de lâ€™adaptateur TAP, des rÃ¨gles du pare-feu et du service Windrop (environ une minute)â€¦
fr.Failed=Impossible dâ€™installer les composants systÃ¨me de Windrop :%n%n%1%n%nJournal complet : %2
fr.StartNow=Lancer Windrop
fr.Desktop=CrÃ©er un raccourci sur le bureau
fr.ClashEgress=Suivre le Wi-Fi de Windrop dans Clash (option pour TUN)
es.Installing=Instalando el controlador, el adaptador TAP, las reglas del firewall y el servicio de Windrop (aprox. un minuto)â€¦
es.Failed=No se pudieron instalar los componentes del sistema de Windrop:%n%n%1%n%nRegistro completo: %2
es.StartNow=Iniciar Windrop
es.Desktop=Crear un acceso directo en el escritorio
es.ClashEgress=Seguir el Wi-Fi de Windrop en Clash (opcional para TUN)
ko.Installing=ëœë¼ì´ë², TAP ì´ëŒí°, ë°©í™ë²½ ê·œì¹™ ë° Windrop ìœë¹ìŠ¤ë¥¼ ì¤ì¹˜í˜ëŠ ì¤ìžëˆë¤(ì½ 1ë¶ ìŒìš)â€¦
ko.Failed=Windrop ìœìŠ¤íœ êµ¬ì± ìšìŒë¥¼ ì¤ì¹˜í˜ì§€ ëª»íˆìŠµëˆë¤.%n%n%1%n%nì ì²´ ë¡œê·¸: %2
ko.StartNow=Windrop ì¤í
ko.Desktop=ë°íƒ í™ë©´ ë°ë¡œ ê°€ê¸° ë§Œë¤ê¸°
ko.ClashEgress=Clashììœ Windrop Wi-Fi ìžë™ ì íƒ (TUN ì¬ìš© ìœ ì íƒ ì¬í­)
ja.Installing=ãƒãƒ©ã¤ãƒãƒ¼ã€TAP ã¢ãƒ€ãƒã¿ãƒ¼ã€ãƒã¡ã¤ã¢ã¦ã©ãƒ¼ãƒ«è¦åã€Windrop ãµãƒ¼ãƒã¹ãã¤ãƒ³ã¹ãƒˆãƒ¼ãƒ«ãã¦ãã¾ã™ï¼ˆç´ 1 åˆï¼â€¦
ja.Failed=Windrop ã®ã·ã¹ãƒãƒ ã³ãƒ³ãƒãƒ¼ãƒãƒ³ãƒˆãã¤ãƒ³ã¹ãƒˆãƒ¼ãƒ«ã§ãã¾ããã§ããŸã€%n%n%1%n%nå®Œå¨ãªãƒ­ã°ï¼š%2
ja.StartNow=Windrop ãèµ·å
ja.Desktop=ãƒã¹ã¯ãƒˆãƒƒãƒã«ã·ãƒ§ãƒ¼ãƒˆã«ãƒƒãƒˆãä½œæˆ
ja.ClashEgress=Clash ã§ Windrop ã® Wi-Fi ã«è¿½å¾ï¼ˆTUN åˆ©ç¨æ™ã®ãªãƒã·ãƒ§ãƒ³ï¼
ru.Installing=Ð£ÑÑÐ°Ð½Ð¾Ð²ÐºÐ° Ð´Ñ€Ð°Ð¹Ð²ÐµÑ€Ð°, Ð°Ð´Ð°Ð¿ÑÐµÑ€Ð° TAP, Ð¿Ñ€Ð°Ð²Ð¸Ð» Ð±Ñ€Ð°Ð½Ð´Ð¼Ð°ÑƒÑÑ€Ð° Ð¸ ÑÐ»ÑƒÐ¶Ð±Ñ Windrop (Ð¾ÐºÐ¾Ð»Ð¾ Ð¼Ð¸Ð½ÑƒÑÑ)â€¦
ru.Failed=ÐÐµ ÑƒÐ´Ð°Ð»Ð¾ÑÑŒ ÑƒÑÑÐ°Ð½Ð¾Ð²Ð¸ÑÑŒ ÑÐ¸ÑÑÐµÐ¼Ð½ÑÐµ ÐºÐ¾Ð¼Ð¿Ð¾Ð½ÐµÐ½ÑÑ Windrop:%n%n%1%n%nÐŸÐ¾Ð»Ð½ÑÐ¹ Ð¶ÑƒÑ€Ð½Ð°Ð»: %2
ru.StartNow=ÐÐ°Ð¿ÑƒÑÑÐ¸ÑÑŒ Windrop
ru.Desktop=Ð¡Ð¾Ð·Ð´Ð°ÑÑŒ ÑÑ€Ð»ÑÐº Ð½Ð° Ñ€Ð°Ð±Ð¾ÑÐµÐ¼ ÑÑÐ¾Ð»Ðµ
ru.ClashEgress=Ð¡Ð»ÐµÐ´Ð¾Ð²Ð°ÑÑŒ Ð·Ð° Wi-Fi Windrop Ð² ÐºÐ»Ð¸ÐµÐ½ÑÐ°Ñ Clash (Ð´Ð»Ñ Ñ€ÐµÐ¶Ð¸Ð¼Ð° TUN)
ru.ServiceDisabled=Windrop Ð¾Ð±Ð½Ð¾Ð²Ð»ÑÐ½. AirDrop Ð¿Ñ€Ð¸Ð¾ÑÑÐ°Ð½Ð¾Ð²Ð»ÐµÐ½, Ð¿Ð¾ÑÐ¾Ð¼Ñƒ ÑÑÐ¾ ÐµÐ³Ð¾ ÑÐ»ÑƒÐ¶Ð±Ð° Windows Ð¾ÑÐºÐ»ÑŽÑÐµÐ½Ð°.%n%nÐ§ÑÐ¾Ð±Ñ ÑÐ½Ð¾Ð²Ð° Ð¿Ð¾Ð»ÑŒÐ·Ð¾Ð²Ð°ÑÑŒÑÑ Ð¸Ð¼, Ð²ÑÐ±ÐµÑ€Ð¸ÑÐµ Ð´Ð»Ñ ÑÐ»ÑƒÐ¶Ð±Ñ Windrop AirDrop ÑÐ¸Ð¿ Ð·Ð°Ð¿ÑƒÑÐºÐ° Â«ÐÐ²ÑÐ¾Ð¼Ð°ÑÐ¸ÑÐµÑÐºÐ¸Â» Ð¸ Ð·Ð°Ð¿ÑƒÑÑÐ¸ÑÐµ ÐµÑ Ð² Â«Ð¡Ð»ÑƒÐ¶Ð±Ð°ÑÂ» Windows.
uk.Installing=ÐÑÑÐ°Ð½Ð¾Ð²Ð»ÐµÐ½Ð½Ñ Ð´Ñ€Ð°Ð¹Ð²ÐµÑ€Ð°, Ð°Ð´Ð°Ð¿ÑÐµÑ€Ð° TAP, Ð¿Ñ€Ð°Ð²Ð¸Ð» Ð±Ñ€Ð°Ð½Ð´Ð¼Ð°ÑƒÐµÑ€Ð° ÑÐ° ÑÐ»ÑƒÐ¶Ð±Ð¸ Windrop (Ð±Ð»Ð¸Ð·ÑŒÐºÐ¾ ÑÐ²Ð¸Ð»Ð¸Ð½Ð¸)â€¦
uk.Failed=ÐÐµ Ð²Ð´Ð°Ð»Ð¾ÑÑ Ð²ÑÑÐ°Ð½Ð¾Ð²Ð¸ÑÐ¸ ÑÐ¸ÑÑÐµÐ¼Ð½Ñ ÐºÐ¾Ð¼Ð¿Ð¾Ð½ÐµÐ½ÑÐ¸ Windrop:%n%n%1%n%nÐŸÐ¾Ð²Ð½Ð¸Ð¹ Ð¶ÑƒÑ€Ð½Ð°Ð»: %2
uk.StartNow=ÐÐ°Ð¿ÑƒÑÑÐ¸ÑÐ¸ Windrop
uk.Desktop=Ð¡ÑÐ²Ð¾Ñ€Ð¸ÑÐ¸ ÑÑ€Ð»Ð¸Ðº Ð½Ð° Ñ€Ð¾Ð±Ð¾ÑÐ¾Ð¼Ñƒ ÑÑÐ¾Ð»Ñ
uk.ClashEgress=Ð¡ÑÐµÐ¶Ð¸ÑÐ¸ Ð·Ð° Wi-Fi Windrop Ñƒ ÐºÐ»ÑÑÐ½ÑÐ°Ñ Clash (Ð´Ð»Ñ Ñ€ÐµÐ¶Ð¸Ð¼Ñƒ TUN)
uk.ServiceDisabled=Windrop Ð¾Ð½Ð¾Ð²Ð»ÐµÐ½Ð¾. AirDrop Ð¿Ñ€Ð¸Ð·ÑƒÐ¿Ð¸Ð½ÐµÐ½Ð¾, Ð±Ð¾ Ð¹Ð¾Ð³Ð¾ ÑÐ»ÑƒÐ¶Ð±Ñƒ Windows Ð²Ð¸Ð¼ÐºÐ½ÐµÐ½Ð¾.%n%nÐ©Ð¾Ð± Ð·Ð½Ð¾Ð²Ñƒ ÐºÐ¾Ñ€Ð¸ÑÑÑƒÐ²Ð°ÑÐ¸ÑÑ Ð½Ð¸Ð¼, ÑƒÑÑÐ°Ð½Ð¾Ð²ÑÑÑŒ Ð´Ð»Ñ ÑÐ»ÑƒÐ¶Ð±Ð¸ Windrop AirDrop ÑÐ¸Ð¿ Ð·Ð°Ð¿ÑƒÑÐºÑƒ Â«ÐÐ²ÑÐ¾Ð¼Ð°ÑÐ¸ÑÐ½Ð¾Â» Ñ Ð·Ð°Ð¿ÑƒÑÑÑÑÑŒ ÑÑ Ð² Â«Ð¡Ð»ÑƒÐ¶Ð±Ð°ÑÂ» Windows.

[Tasks]
#ifndef WpfRollback
Name: "mcp"; Description: "{cm:Mcp}"
#endif
Name: "desktop"; Description: "{cm:Desktop}"

[Files]
#ifdef WpfRollback
Source: "..\build\stage-wpf\*"; DestDir: "{tmp}\Windrop-stage"; Flags: recursesubdirs ignoreversion deleteafterinstall
#else
Source: "..\build\stage\Windrop-mcp.exe"; DestDir: "{tmp}\Windrop-stage"; Tasks: mcp; Flags: ignoreversion deleteafterinstall
Source: "..\build\stage\*"; Excludes: "Windrop-mcp.exe"; DestDir: "{tmp}\Windrop-stage"; Flags: recursesubdirs ignoreversion deleteafterinstall
#endif

[Icons]
; The AppUserModelID lets Windows show Windrop's notifications under its own name.
; All Start menu entries live in one Windrop folder (#326).
Name: "{autoprograms}\Windrop\Windrop"; Filename: "{app}\Windrop.exe"; AppUserModelID: "Windrop.app"
Name: "{autodesktop}\Windrop"; Filename: "{app}\Windrop.exe"; AppUserModelID: "Windrop.app"; Tasks: desktop
; One-click rollback: gives the Wi-Fi card back to Intel's driver (restore.ps1).
Name: "{autoprograms}\Windrop\Windrop - restore Windows Wi-Fi"; Filename: "{app}\restore.cmd"; IconFilename: "{sys}\netshell.dll"; IconIndex: 0
; Diagnostic report for bug reports: logs and system details, redacted (report.ps1).
Name: "{autoprograms}\Windrop\Windrop - diagnostic report"; Filename: "{app}\report.cmd"; IconFilename: "{sys}\imageres.dll"; IconIndex: 76

[InstallDelete]
; Versions before 2.7.7 put the shortcuts straight into Programs.
Type: files; Name: "{autoprograms}\Windrop.lnk"
Type: files; Name: "{autoprograms}\Windrop - restore Windows Wi-Fi.lnk"
Type: files; Name: "{autoprograms}\Windrop - diagnostic report.lnk"
; 2.5 and 2.6 also put these two there (#481); the plugin store replaced them.
Type: files; Name: "{autoprograms}\Windrop - enable Clash TUN switching.lnk"
Type: files; Name: "{autoprograms}\Windrop - disable Clash TUN switching.lnk"

[Run]
; Started as the signed-in user: the first start registers the Explorer
; "ç¨ Windrop åé€" menu, Send To and the notification protocol for that user.
Filename: "{app}\Windrop.exe"; Parameters: "{code:GetClientParameters}"; Description: "{cm:StartNow}"; Flags: postinstall nowait skipifsilent runasoriginaluser; Check: ShouldLaunchClient

[UninstallRun]
Filename: "{app}\Windrop-flclash-link.exe"; Parameters: "--disable"; Flags: waituntilterminated skipifdoesntexist runhidden; RunOnceId: "Windrop-clashegress"
Filename: "{app}\Windrop.exe"; Parameters: "--unregister"; Flags: waituntilterminated skipifdoesntexist runhidden; RunOnceId: "Windrop-unregister"
; -Inno keeps the running uninstaller alive and lets Setup remove the shortcuts,
; the Add/Remove Programs entry and its own files after uninstall.ps1 returns.
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\uninstall.ps1"" -Target ""{app}"" -Inno"; \
  Flags: runhidden waituntilterminated; RunOnceId: "Windrop-uninstall"

[Code]
var
  InstallFailed: Boolean;
  ServiceDisabled: Boolean;

function CommandLineHas(const Switch: String): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), Switch) = 0 then
      Result := True;
end;

// Windows networking installs do not depend on the AirDrop service.
function LanShareOnlyInstall: Boolean;
begin
  Result := FileExists(ExpandConstant('{app}\lan-share-only'));
end;

function GetClientParameters(Param: String): String;
begin
  if LanShareOnlyInstall then
    Result := '--settings'
  else
    Result := '';
end;

function ClashModuleOn: Boolean;
var
  Json: AnsiString;
begin
  Result := LoadStringFromFile(ExpandConstant('{app}\modules.json'), Json) and (Pos('"clash"', String(Json)) > 0);
end;

function ShouldLaunchClient: Boolean;
begin
  Result := not InstallFailed and (not ServiceDisabled or LanShareOnlyInstall);
end;

function GetCustomSetupExitCode: Integer;
begin
  if InstallFailed then
    Result := 1
  else
    Result := 0;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
  Lines: TArrayOfString;
  Err: String;
  LogPath: String;
  LaunchArgs: String;
  StartType: Cardinal;
  Watcher: String;
  WatcherCode: Integer;
  PowerShell: String;
  I: Integer;
begin
  if CurStep <> ssPostInstall then Exit;
  Watcher := ExpandConstant('{app}\Windrop-flclash-link.exe');
  if FileExists(Watcher) then
    if (not ExecAsOriginalUser(Watcher, '--stop', ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, WatcherCode)) or
        (WatcherCode <> 0) then
      Log('Could not signal the previous Clash TUN watcher.');
  WizardForm.StatusLabel.Caption := CustomMessage('Installing');
  LogPath := ExpandConstant('{commonappdata}\Windrop\install.log');
  // The files are copied by now, so the bar stood full and still for the half
  // minute or more the driver, TAP and service take, and looked stuck (#45):
  // let it run while install.ps1 works.
  WizardForm.ProgressGauge.Style := npbstMarquee;
  PowerShell := ExpandConstant('{win}\sysnative\WindowsPowerShell\v1.0\powershell.exe');
  if not FileExists(PowerShell) then
    PowerShell := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  try
    if not Exec(PowerShell,
        '-NoProfile -ExecutionPolicy Bypass -File "' + ExpandConstant('{tmp}\Windrop-stage\install.ps1') +
        '" -Target "' + ExpandConstant('{app}') + '" -Modules auto',
        '', SW_HIDE, ewWaitUntilTerminated, Code) then
      Code := -1;
  finally
    WizardForm.ProgressGauge.Style := npbstNormal;
  end;
  if Code <> 0 then
  begin
    InstallFailed := True;
    // install.ps1 writes UTF-8 (with a BOM); LoadStringFromFile read it as ANSI,
    // which garbled Windows' own Chinese error text and showed the BOM as a stray character.
    Err := '';
    if LoadStringsFromFile(ExpandConstant('{commonappdata}\Windrop\install-error.txt'), Lines) then
      for I := 0 to GetArrayLength(Lines) - 1 do
        Err := Err + Lines[I] + #13#10;
    Err := Trim(Err);
    if Err = '' then
      Err := 'install.ps1 exit code ' + IntToStr(Code);
    SuppressibleMsgBox(FmtMessage(CustomMessage('Failed'), [Err, LogPath]), mbError, MB_OK, IDOK);
  end
  else
  begin
    // Clash TUN switching stays on after an update when the plugin store had it on.
    if ClashModuleOn and FileExists(Watcher) then
      if not ExecAsOriginalUser(Watcher, '--enable', ExpandConstant('{app}'), SW_HIDE, ewNoWait, Code) then
        Log(Format('Could not enable the Clash TUN watcher (error %d).', [Code]));
    // The Wi-Fi recovery script disables the service; keep it that way (#199).
    if RegQueryDWordValue(HKLM, 'SYSTEM\CurrentControlSet\Services\WindropService', 'Start', StartType) and
        (StartType = 4) and not LanShareOnlyInstall then
    begin
      ServiceDisabled := True;
      Log('WindropService is disabled. Skipping client launch.');
      if not WizardSilent then
        SuppressibleMsgBox(CustomMessage('ServiceDisabled'), mbInformation, MB_OK, IDOK);
    end
    else if WizardSilent then
    begin
      // Non-postinstall [Run] entries execute before this hook copies the new client.
      LaunchArgs := '--background';
      if CommandLineHas('/SHOWAPP') then
        if LanShareOnlyInstall then LaunchArgs := '--settings' else LaunchArgs := '';
      if not ExecAsOriginalUser(ExpandConstant('{app}\Windrop.exe'), LaunchArgs,
          ExpandConstant('{app}'), SW_SHOWNORMAL, ewNoWait, Code) then
        Log(Format('Could not start the installed client (error %d).', [Code]));
    end;
  end;
end;


