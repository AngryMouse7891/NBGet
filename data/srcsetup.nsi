; 该脚本使用 HM VNISEdit 脚本编辑器向导产生

; 安装程序初始定义常量
!define PRODUCT_NAME "NBGet CLI Downloader (SOURCE CODE ONLY)"
!define PRODUCT_VERSION "0.2.0"
!define PRODUCT_PUBLISHER "AngryMouse7891"
!define PRODUCT_WEB_SITE "https://github.com/AngryMouse7891/NBGet"
!define PRODUCT_UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}"
!define PRODUCT_UNINST_ROOT_KEY "HKLM"

SetCompressor lzma

; ------ MUI 现代界面定义 (1.67 版本以上兼容) ------
!include "MUI.nsh"

; MUI 预定义常量
!define MUI_ABORTWARNING
!define MUI_ICON "${NSISDIR}\Contrib\Graphics\Icons\modern-install.ico"
!define MUI_UNICON "${NSISDIR}\Contrib\Graphics\Icons\modern-uninstall.ico"

; 语言选择窗口常量设置
!define MUI_LANGDLL_REGISTRY_ROOT "${PRODUCT_UNINST_ROOT_KEY}"
!define MUI_LANGDLL_REGISTRY_KEY "${PRODUCT_UNINST_KEY}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "NSIS:Language"

; 欢迎页面
!insertmacro MUI_PAGE_WELCOME
; 许可协议页面
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
; 安装目录选择页面
!insertmacro MUI_PAGE_DIRECTORY
; 安装过程页面
!insertmacro MUI_PAGE_INSTFILES
; 安装完成页面
!insertmacro MUI_PAGE_FINISH

; 安装卸载过程页面
!insertmacro MUI_UNPAGE_INSTFILES

; 安装界面包含的语言设置
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"

; 安装预释放文件
!insertmacro MUI_RESERVEFILE_LANGDLL
!insertmacro MUI_RESERVEFILE_INSTALLOPTIONS

; ------ MUI 现代界面定义结束 ------

Name "${PRODUCT_NAME} ${PRODUCT_VERSION}"
OutFile "..\target\srcsetup\nbget-${PRODUCT_VERSION}-srcsetup.exe"
InstallDir "$PROGRAMFILES\nbget-src"
ShowInstDetails show
ShowUnInstDetails show

Section "MainSection" SEC01
  SetOutPath "$INSTDIR"
  SetOverwrite ifnewer
  File /r "..\.agents\*.*"
  File /r "..\.claude\*.*"
  File /r "..\.github\*.*"
  File /r "..\.vscode\*.*"
  File /r "..\benches\*.*"
  File /r "*.*"
  File /r "..\docs\*.*"
  File /r "..\scripts\*.*"
  File /r "..\src\*.*"
  File "..\zensical.toml"
  File "..\rust-toolchain.toml"
  File "..\requirements.txt"
  File "..\README.md"
  File "..\Makefile.toml"
  File "..\LICENSE"
  File "..\CLAUDE.md"
  File "..\Cargo.toml"
  File "..\Cargo.lock"
  File "..\build.rs"
  File "..\AGENTS.md"
  File "..\.octocov.yml"
  File "..\.gitignore"
SectionEnd

Section -AdditionalIcons
  CreateDirectory "$SMPROGRAMS\NBGet CLI Downloader (SOURCE CODE ONLY)"
  CreateShortCut "$SMPROGRAMS\NBGet CLI Downloader (SOURCE CODE ONLY)\Uninstall.lnk" "$INSTDIR\uninst.exe"
SectionEnd

Section -Post
  WriteUninstaller "$INSTDIR\uninst.exe"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "DisplayName" "$(^Name)"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "UninstallString" "$INSTDIR\uninst.exe"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "URLInfoAbout" "${PRODUCT_WEB_SITE}"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "Publisher" "${PRODUCT_PUBLISHER}"
SectionEnd

#-- 根据 NSIS 脚本编辑规则，所有 Function 区段必须放置在 Section 区段之后编写，以避免安装程序出现未可预知的问题。--#

Function .onInit
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd

/******************************
 *  以下是安装程序的卸载部分  *
 ******************************/

Section Uninstall
  Delete "$INSTDIR\uninst.exe"
  Delete "$INSTDIR\.gitignore"
  Delete "$INSTDIR\.octocov.yml"
  Delete "$INSTDIR\AGENTS.md"
  Delete "$INSTDIR\build.rs"
  Delete "$INSTDIR\Cargo.lock"
  Delete "$INSTDIR\Cargo.toml"
  Delete "$INSTDIR\CLAUDE.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Makefile.toml"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\requirements.txt"
  Delete "$INSTDIR\rust-toolchain.toml"
  Delete "$INSTDIR\zensical.toml"

  Delete "$SMPROGRAMS\NBGet CLI Downloader (SOURCE CODE ONLY)\Uninstall.lnk"

  RMDir "$SMPROGRAMS\NBGet CLI Downloader (SOURCE CODE ONLY)"

  RMDir /r "$INSTDIR\workflows"
  RMDir /r "$INSTDIR\skills"
  RMDir /r "$INSTDIR\rules"
  RMDir /r "$INSTDIR\img"

  RMDir "$INSTDIR"

  DeleteRegKey ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}"
  SetAutoClose true
SectionEnd

#-- 根据 NSIS 脚本编辑规则，所有 Function 区段必须放置在 Section 区段之后编写，以避免安装程序出现未可预知的问题。--#

Function un.onInit
!insertmacro MUI_UNGETLANGUAGE
  MessageBox MB_ICONQUESTION|MB_YESNO|MB_DEFBUTTON2 "Uninstall NBGet source code?" IDYES +2
  Abort
FunctionEnd

Function un.onUninstSuccess
  HideWindow
  MessageBox MB_ICONINFORMATION|MB_OK "Suscefully uninstalled $(^Name)."
FunctionEnd
