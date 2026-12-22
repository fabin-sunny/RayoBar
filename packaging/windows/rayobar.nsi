Unicode true
Name "RayoBar"
Icon "..\..\assets\icons\rayobar.ico"
UninstallIcon "..\..\assets\icons\rayobar.ico"
OutFile "..\..\dist\RayoBar-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\RayoBar"
RequestExecutionLevel user
!ifndef BIN
!define BIN "..\..\target\release"
!endif
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\RayoBar"
Page components
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "RayoBar"
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${BIN}\rayobar.exe"
  File "${BIN}\rayobar-indexerd.exe"
  File "..\..\assets\icons\rayobar.ico"
  File "..\..\LICENSE-MIT"
  File "..\..\LICENSE-APACHE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\RayoBar.lnk" "$INSTDIR\rayobar.exe" "" "$INSTDIR\rayobar.ico"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "RayoBar"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\rayobar.ico"
SectionEnd

Section /o "Start hidden at sign-in"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "RayoBar" '"$INSTDIR\rayobar.exe" --hidden'
SectionEnd

Section "Uninstall"
  ExecWait '"$INSTDIR\rayobar.exe" quit'
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "RayoBar"
  DeleteRegKey HKCU "${UNINSTALL}"
  Delete "$SMPROGRAMS\RayoBar.lnk"
  Delete "$INSTDIR\rayobar-indexerd.exe"
  Delete "$INSTDIR\rayobar.exe"
  Delete "$INSTDIR\rayobar.ico"
  Delete "$INSTDIR\LICENSE-MIT"
  Delete "$INSTDIR\LICENSE-APACHE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
