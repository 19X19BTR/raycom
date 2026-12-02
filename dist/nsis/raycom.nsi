!include "MUI2.nsh"
!include "x64.nsh"

Name "Raycom"
OutFile "Raycom-Setup-x64.exe"
Unicode true
RequestExecutionLevel admin
InstallDir "$PROGRAMFILES64\Raycom"
InstallDirRegKey HKLM "Software\Raycom" "InstallDir"
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
Icon "raycom.ico"
UninstallIcon "raycom.ico"
!define MUI_ICON "raycom.ico"
!define MUI_UNICON "raycom.ico"
!define MUI_FINISHPAGE_RUN ""
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"

Section "Install"
  SetOutPath "$INSTDIR"
  ; 覆盖更新：先停服务与界面
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -Command "Stop-ScheduledTask -TaskName raycom-ui -ErrorAction SilentlyContinue; Stop-Service RaycomInput -Force -ErrorAction SilentlyContinue; Get-Process Raycom,raycom-backend,raycom-agent -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue"'
  Sleep 1500

  File "Raycom.exe"
  File "raycom-backend.exe"
  File "raycom-agent.exe"
  File "raycom-service.exe"
  File "raycom-crash-collector.exe"
  File "raycom-update-worker.exe"
  File "install.ps1"
  File "uninstall.ps1"
  File "/oname=$INSTDIR\\raycom.ico" "raycom.ico"

  ; 服务 / ACL / 防火墙 / 登录启动 全部交给脚本，避免两套逻辑
  nsExec::ExecToLog 'cmd /c powershell -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\install.ps1" > C:\dev\nsis-install.log 2>&1'

  WriteRegStr HKLM "Software\Raycom" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Raycom" "DisplayName" "Raycom"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Raycom" "DisplayVersion" "1.0.0"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Raycom" "Publisher" "Raycom"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Raycom" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Raycom" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Raycom" "NoRepair" 1
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Raycom"
  CreateShortCut "$SMPROGRAMS\Raycom\Raycom.lnk" "$INSTDIR\Raycom.exe"
  CreateShortCut "$SMPROGRAMS\Raycom\卸载 Raycom.lnk" "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\uninstall.ps1"'
  Delete "$INSTDIR\*.exe"
  Delete "$INSTDIR\*.ps1"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Raycom"
  DeleteRegKey HKLM "Software\Raycom"
  RMDir /r "$SMPROGRAMS\Raycom"
SectionEnd
