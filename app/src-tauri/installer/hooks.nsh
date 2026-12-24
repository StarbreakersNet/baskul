; Ce que l'installateur Windows de Tauri ne sait pas de Baskul. Inclus en tête de son script : une
; macro peut utiliser ce que ce script définit plus loin, pas le code écrit hors d'une macro.

!define MUI_CUSTOMFUNCTION_GUIINIT PrepareSetup
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

; Le dossier par défaut de Tauri, %LOCALAPPDATA%\Baskul, est celui des fichiers temporaires de Baskul
!macro UseProgramsFolder
  ${If} $INSTDIR == "$LOCALAPPDATA\${PRODUCTNAME}"
    StrCpy $INSTDIR "$LOCALAPPDATA\Programs\${PRODUCTNAME}"
  ${EndIf}
!macroend

; Y compris une copie lancée d'un autre dossier : Baskul ne tourne qu'une fois, elle répondrait à la
; place de celle installée
!macro CloseBaskul
  nsis_tauri_utils::FindProcessCurrentUser "${MAINBINARYNAME}.exe"
  Pop $0
  ${If} $0 = 0
    ${If} $PassiveMode <> 1
      nsis_tauri_utils::StrReplace "$(appRunningOkKill)" "{{product_name}}" "${PRODUCTNAME}"
      Pop $1
      ${If} ${Cmd} `MessageBox MB_OKCANCEL|MB_ICONINFORMATION "$1" /SD IDOK IDCANCEL`
        Abort
      ${EndIf}
    ${EndIf}
    nsis_tauri_utils::KillProcessCurrentUser "${MAINBINARYNAME}.exe"
    Pop $0
    Sleep 500
  ${EndIf}
!macroend

; Sans rapport avec la dernière page : premier crochet où une fonction peut lire les variables de Tauri
!macro NSIS_HOOK_PREFINISHPAGE
  Function PrepareSetup
    !insertmacro UseProgramsFolder
    ; Par-dessus une autre version, Tauri propose de la désinstaller d'abord : le désinstallateur, qui
    ; hérite de cette variable, sait alors que Baskul revient
    ReadRegStr $0 SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${If} $0 != ""
    ${AndIf} $0 != "${VERSION}"
      System::Call 'kernel32::SetEnvironmentVariable(t "BASKUL_REINSTALL", t "1")'
    ${EndIf}
  FunctionEnd
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro UseProgramsFolder
  SetOutPath $INSTDIR
  !insertmacro CloseBaskul
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Le lancement au démarrage d'un Baskul sorti du zip, ou celui noté par la désinstallation, passe au
  ; programme installé et garde ses options (--config)
  ReadRegStr $0 HKCU "${RUN_KEY}" "${PRODUCTNAME}"
  ${If} $0 == ""
    ReadRegStr $0 SHCTX "${MANUPRODUCTKEY}" "StartCommand"
  ${EndIf}
  ${If} $0 != ""
    ${StrLoc} $2 "$0" '.exe"' ">"
    ${If} $2 == ""
      StrCpy $1 ""
    ${Else}
      IntOp $2 $2 + 5
      StrCpy $1 "$0" "" $2
    ${EndIf}
    WriteRegStr HKCU "${RUN_KEY}" "${PRODUCTNAME}" '"$INSTDIR\${MAINBINARYNAME}.exe"$1'
  ${EndIf}
  DeleteRegValue SHCTX "${MANUPRODUCTKEY}" "StartCommand"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro CloseBaskul
  Delete "$INSTDIR\${MAINBINARYNAME}.exe.old"

  ReadEnvStr $0 "BASKUL_REINSTALL"
  ${If} $0 == "1"
    ; Garde le lancement au démarrage, les raccourcis et les données
    StrCpy $UpdateMode 1
  ${Else}
    ; Tauri retire ce lancement ; une prochaine installation le remet
    ReadRegStr $0 HKCU "${RUN_KEY}" "${PRODUCTNAME}"
    ${If} $0 != ""
      WriteRegStr SHCTX "${MANUPRODUCTKEY}" "StartCommand" "$0"
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    SetShellVarContext current
    ; Les notifications (register_notification_source)
    DeleteRegKey HKCU "Software\Classes\AppUserModelId\${BUNDLEID}"
    ; Mises à jour téléchargées, fichiers reçus par le presse-papiers
    RMDir /r "$LOCALAPPDATA\${PRODUCTNAME}"
    ; Tauri ne retire que les dossiers au nom de l'identifiant de l'app
    ${If} $DeleteAppDataCheckboxState = 1
      RMDir /r "$APPDATA\${PRODUCTNAME}"
    ${EndIf}
  ${EndIf}
!macroend
