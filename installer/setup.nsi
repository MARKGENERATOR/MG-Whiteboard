Unicode true
Target amd64-unicode
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!define REGKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\MG Whiteboard"
!ifndef PAYLOAD
 !error "Define PAYLOAD"
!endif
!ifndef OUTPUT
 !error "Define OUTPUT"
!endif
!ifndef APPICON
 !error "Define APPICON"
!endif
!ifndef FILES_INCLUDE
 !error "Define FILES_INCLUDE"
!endif
!ifndef DELETE_INCLUDE
 !error "Define DELETE_INCLUDE"
!endif
Name "MG Whiteboard"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\MG Whiteboard"
RequestExecutionLevel user
SetCompressor /SOLID lzma
CRCCheck force
SetOverwrite on
BrandingText "MARK GENERATOR"
Icon "${APPICON}"
UninstallIcon "${APPICON}"
VIProductVersion "2.1.27.21"
VIFileVersion "2.1.27.21"
VIAddVersionKey /LANG=1033 "ProductName" "MG Whiteboard"
VIAddVersionKey /LANG=1033 "CompanyName" "MARK GENERATOR"
VIAddVersionKey /LANG=1033 "FileDescription" "MG Whiteboard Setup (Windows x64)"
VIAddVersionKey /LANG=1033 "FileVersion" "2.1.27.21"
VIAddVersionKey /LANG=1033 "ProductVersion" "2.1.27.21"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Copyright (c) 2026 PLAV"
VIAddVersionKey /LANG=1033 "OriginalFilename" "MG-Whiteboard-Setup-v2.01.27-r21-win-x64.exe"

!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Установка MG Whiteboard"
!define MUI_WELCOMEPAGE_TEXT "Версия v2.01.27 r21, Windows x64.$\r$\n$\r$\nЗакройте MG Whiteboard перед обновлением. Программа будет установлена только для текущего пользователя, без прав администратора.$\r$\n$\r$\nВаши документы и настройки не удаляются."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Russian"

Function .onInit
 SetShellVarContext current
 SetRegView 64
 StrCpy $INSTDIR "$LOCALAPPDATA\Programs\MG Whiteboard"
 ${IfNot} ${RunningX64}
  MessageBox MB_OK|MB_ICONSTOP "Требуется Windows x64."
  Abort
 ${EndIf}
 ${IfNot} ${AtLeastWin10}
  MessageBox MB_OK|MB_ICONSTOP "Требуется Windows 10 или 11."
  Abort
 ${EndIf}
 ; Do not overwrite a newer in-place application version.
 IfFileExists "$INSTDIR\MG-Whiteboard.exe" 0 check_done
 ClearErrors
 GetDLLVersion "$INSTDIR\MG-Whiteboard.exe" $0 $1
 IfErrors check_block
 IntCmpU $0 131073 check_low check_done check_block
 check_low:
 IntCmpU $1 1769493 check_done check_done check_block
 check_block:
 MessageBox MB_OK|MB_ICONSTOP "Найдена неизвестная или более новая версия. Установка отменена."
 Abort
 check_done:
 ; Never overwrite a previous recovery copy.
 IfFileExists "$INSTDIR\MGWB-install-backup.exe" 0 +3
 MessageBox MB_OK|MB_ICONSTOP "Найдена резервная копия после предыдущей установки. Проверьте папку программы перед повторной установкой."
 Abort
FunctionEnd

Section "MG Whiteboard (обязательно)" SecMain
 SectionIn RO
 SetOutPath "$INSTDIR"
 ; Stage the exact verified release binary before replacing any old copy.
 ClearErrors
 File /oname=MGWB-install-new.exe "${PAYLOAD}/MG-Whiteboard.exe"
 IfErrors install_failed
 IfFileExists "$INSTDIR\MG-Whiteboard.exe" 0 install_new
 ClearErrors
 Rename "$INSTDIR\MG-Whiteboard.exe" "$INSTDIR\MGWB-install-backup.exe"
 IfErrors install_failed
 install_new:
 ClearErrors
 Rename "$INSTDIR\MGWB-install-new.exe" "$INSTDIR\MG-Whiteboard.exe"
 IfErrors restore_backup
 !include "${FILES_INCLUDE}"
 IfErrors rollback
 ClearErrors
 SetOutPath "$INSTDIR"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 IfErrors rollback
 Delete "$INSTDIR\MGWB-install-backup.exe"
 CreateDirectory "$SMPROGRAMS\MG Whiteboard"
 CreateShortcut "$SMPROGRAMS\MG Whiteboard\MG Whiteboard.lnk" "$INSTDIR\MG-Whiteboard.exe" "" "$INSTDIR\MG-Whiteboard.exe" 0
 CreateShortcut "$SMPROGRAMS\MG Whiteboard\Удалить MG Whiteboard.lnk" "$INSTDIR\Uninstall.exe"
 WriteRegStr HKCU "${REGKEY}" "DisplayName" "MG Whiteboard"
 WriteRegStr HKCU "${REGKEY}" "DisplayVersion" "2.01.27 r21"
 WriteRegStr HKCU "${REGKEY}" "Publisher" "MARK GENERATOR"
 WriteRegStr HKCU "${REGKEY}" "URLInfoAbout" "https://github.com/MARKGENERATOR/MG-Whiteboard"
 WriteRegStr HKCU "${REGKEY}" "DisplayIcon" "$INSTDIR\MG-Whiteboard.exe"
 WriteRegStr HKCU "${REGKEY}" "InstallLocation" "$INSTDIR"
 WriteRegStr HKCU "${REGKEY}" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
 WriteRegStr HKCU "${REGKEY}" "QuietUninstallString" '$\"$INSTDIR\Uninstall.exe$\" /S'
 WriteRegDWORD HKCU "${REGKEY}" "NoModify" 1
 WriteRegDWORD HKCU "${REGKEY}" "NoRepair" 1
 ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
 WriteRegDWORD HKCU "${REGKEY}" "EstimatedSize" $0
 Goto install_done
 rollback:
 Delete "$INSTDIR\MG-Whiteboard.exe"
 restore_backup:
 IfFileExists "$INSTDIR\MGWB-install-backup.exe" 0 install_failed
 Rename "$INSTDIR\MGWB-install-backup.exe" "$INSTDIR\MG-Whiteboard.exe"
 install_failed:
 Delete "$INSTDIR\MGWB-install-new.exe"
 MessageBox MB_OK|MB_ICONSTOP "Установка не завершена. Закройте программу и проверьте папку установки."
 SetErrorLevel 1
 Quit
 install_done:
SectionEnd

Section /o "Ярлык на рабочем столе" SecDesktop
 CreateShortcut "$DESKTOP\MG Whiteboard.lnk" "$INSTDIR\MG-Whiteboard.exe" "" "$INSTDIR\MG-Whiteboard.exe" 0
SectionEnd

Function un.onInit
 SetShellVarContext current
 SetRegView 64
 ; Fixed per-user path, never delete an arbitrary directory via command arguments.
 StrCpy $INSTDIR "$LOCALAPPDATA\Programs\MG Whiteboard"
FunctionEnd

Section "Uninstall"
 ClearErrors
 Delete "$INSTDIR\MG-Whiteboard.exe"
 IfErrors uninstall_failed
 !include "${DELETE_INCLUDE}"
 Delete "$SMPROGRAMS\MG Whiteboard\MG Whiteboard.lnk"
 Delete "$SMPROGRAMS\MG Whiteboard\Удалить MG Whiteboard.lnk"
 RMDir "$SMPROGRAMS\MG Whiteboard"
 Delete "$DESKTOP\MG Whiteboard.lnk"
 DeleteRegKey HKCU "${REGKEY}"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
 Goto uninstall_done
 uninstall_failed:
 MessageBox MB_OK|MB_ICONSTOP "Закройте MG Whiteboard перед удалением."
 SetErrorLevel 1
 Quit
 uninstall_done:
SectionEnd
