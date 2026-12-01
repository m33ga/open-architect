; Installer hooks of the per-user NSIS installer (docs/decisions/0011).
;
; The `open-architect` command line executable is installed to
; $INSTDIR\bin, a directory that holds nothing else, and that directory is
; added to the user's PATH so `open-architect` works in a new terminal
; (NFR-121). Only the entry this installer added is ever removed again.
;
; It also lists the application under "Open with" for .qea and .qeax, and
; removes what it registered for them on uninstall.
;
; Options:
;   /NOPATH   do not add the directory to PATH. In-app updates remember
;             it; an installer run by hand over an existing installation
;             first runs the old uninstaller, which forgets it, so pass
;             /NOPATH again then.
;
; The PATH value is edited in PowerShell through the registry API, which
; reads it without expanding %VARIABLES% and writes it back with its type
; (REG_EXPAND_SZ), so references such as %USERPROFILE% in other entries
; survive. NSIS's own string functions are limited to 1024 characters,
; which a long PATH exceeds. A failed edit is logged and never fails the
; installation.

!define OA_SETTINGS_KEY "Software\Open Architect\Installer"

; Edits the user PATH. ACTION is "add" or "remove".
!macro OA_EDIT_USER_PATH ACTION
  nsExec::ExecToLog `"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "$$dir = '$INSTDIR\bin'; $$key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment'); $$old = [string]$$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames'); $$kind = if ($$old -eq '') { 'ExpandString' } else { $$key.GetValueKind('Path') }; $$keep = @($$old -split ';' | Where-Object { $$_ -ne '' -and $$_.TrimEnd('\') -ne $$dir }); if ('${ACTION}' -eq 'add') { $$keep += $$dir }; $$new = $$keep -join ';'; if ($$new -ne $$old) { if ($$new -eq '') { $$key.DeleteValue('Path') } else { $$key.SetValue('Path', $$new, $$kind) } }; $$key.Close()"`
  Pop $0
  ${If} $0 != 0
    DetailPrint "Open Architect: could not ${ACTION} $INSTDIR\bin on PATH (exit code $0)"
  ${EndIf}
  ; Tell running programs, Explorer in particular, that the environment
  ; changed, so terminals started from now on see the new PATH.
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
!macroend

; The file class Tauri registers for .qea and .qeax (bundle.fileAssociations).
!define OA_FILE_CLASS "Open Architect project"

; Lists the application under "Open with" for EXT even when another program
; becomes the default for it later.
!macro OA_OPEN_WITH EXT
  WriteRegStr SHCTX "Software\Classes\.${EXT}\OpenWithProgids" "${OA_FILE_CLASS}" ""
!macroend

; Removes what the installer added under .EXT. Tauri's own unassociation
; restores the previous default program but leaves its backup value, and
; with it the key, behind; after an upgrade the "previous" program it
; restores is this one, whose file class it has just deleted. A default
; that names nothing or this file class is removed, and then a key with
; nothing else in it; one another program uses is kept.
!macro OA_CLEAN_EXTENSION EXT
  DeleteRegValue SHCTX "Software\Classes\.${EXT}\OpenWithProgids" "${OA_FILE_CLASS}"
  DeleteRegKey /ifempty SHCTX "Software\Classes\.${EXT}\OpenWithProgids"
  DeleteRegValue SHCTX "Software\Classes\.${EXT}" "${OA_FILE_CLASS}_backup"
  ReadRegStr $0 SHCTX "Software\Classes\.${EXT}" ""
  ${If} $0 == ""
  ${OrIf} $0 == "${OA_FILE_CLASS}"
    DeleteRegValue SHCTX "Software\Classes\.${EXT}" ""
    ClearErrors
    EnumRegValue $0 SHCTX "Software\Classes\.${EXT}" 0
    ${If} $0 == ""
      DeleteRegKey /ifempty SHCTX "Software\Classes\.${EXT}"
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  Push $0
  Push $1
  ClearErrors
  ${GetOptions} $CMDLINE "/NOPATH" $1
  ${IfNot} ${Errors}
    WriteRegDWORD HKCU "${OA_SETTINGS_KEY}" "NoPath" 1
  ${ElseIf} $UpdateMode <> 1
    ; A fresh, interactive or silent installation without /NOPATH.
    DeleteRegValue HKCU "${OA_SETTINGS_KEY}" "NoPath"
  ${EndIf}
  !insertmacro OA_OPEN_WITH "qea"
  !insertmacro OA_OPEN_WITH "qeax"
  ReadRegDWORD $1 HKCU "${OA_SETTINGS_KEY}" "NoPath"
  ${If} $1 = 1
    DetailPrint "Open Architect: $INSTDIR\bin is not added to PATH (/NOPATH)"
  ${Else}
    !insertmacro OA_EDIT_USER_PATH "add"
  ${EndIf}
  Pop $1
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; An update runs the old uninstaller first; the new installation adds the
  ; same entry again, so it is only removed for a real uninstallation.
  Push $0
  ${If} $UpdateMode <> 1
    !insertmacro OA_EDIT_USER_PATH "remove"
    DeleteRegKey HKCU "${OA_SETTINGS_KEY}"
    DeleteRegKey /ifempty HKCU "Software\Open Architect"
  ${EndIf}
  Pop $0
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Push $0
  !insertmacro OA_CLEAN_EXTENSION "qea"
  !insertmacro OA_CLEAN_EXTENSION "qeax"
  Pop $0
!macroend
