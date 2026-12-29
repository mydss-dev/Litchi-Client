; Do not let the generic Tauri installer forcibly terminate the app. Its
; normal exit restores the system proxy and stops its TUN/WFP session.
!macro LITCHI_REQUIRE_CLOSED
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro RestartManager_StartSession $RestartManagerSession
    ${If} $RestartManagerSession == ""
      SetErrorLevel 1
      Abort "Cannot verify that Litchi Preview has exited."
    ${EndIf}
    !insertmacro RestartManager_RegisterFile $RestartManagerSession "$INSTDIR\${MAINBINARYNAME}.exe"
    ${If} $0 = 0
      System::Call 'RSTRTMGR::RmGetList(p $RestartManagerSession, *i .r1, *i .r2, p 0, *i .r3) i .r0'
    ${EndIf}
    Push $0
    !insertmacro RestartManager_EndSession $RestartManagerSession
    Pop $0
    ${If} $0 <> 0
      SetErrorLevel 1
      Abort "Quit Litchi Preview from the tray before installing or uninstalling."
    ${EndIf}
  ${EndIf}
!macroend

; Only stop/remove a service whose executable command is exactly ours.
; The elevated Go executable independently verifies SCM ownership again.
!macro LITCHI_REMOVE_OWNED_SERVICE
  ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Services\LitchiTunService" "ImagePath"
  ${If} $0 == '$\"$INSTDIR\litchi-core.exe$\" tun-service run'
  ${OrIf} $0 == "$INSTDIR\litchi-core.exe tun-service run"
    ${IfNot} ${FileExists} "$INSTDIR\litchi-core.exe"
      SetErrorLevel 1
      Abort "Litchi Preview TUN executable is missing; cannot safely remove its service."
    ${EndIf}
    nsExec::ExecToStack '$\"$INSTDIR\litchi-core.exe$\" tun-service uninstall'
    Pop $0
    Pop $1
    ${If} $0 != 0
      SetErrorLevel 1
      Abort "Litchi Preview TUN service could not be safely removed."
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro LITCHI_REQUIRE_CLOSED
  !insertmacro LITCHI_REMOVE_OWNED_SERVICE
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro LITCHI_REQUIRE_CLOSED
  !insertmacro LITCHI_REMOVE_OWNED_SERVICE
  ; HKCU is the actual invoking account, not every user's registry.
  ; Never remove a launch entry whose exact command belongs elsewhere.
  ${If} $UpdateMode <> 1
    ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LitchiPreview"
    ${If} $0 == '$\"$INSTDIR\${MAINBINARYNAME}.exe$\"'
    ${OrIf} $0 == '$\"$INSTDIR\${MAINBINARYNAME}.exe$\" --silent'
      DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LitchiPreview"
    ${EndIf}
  ${EndIf}
!macroend
