; v1.0.0 (English only) already stored "Installer Language" in the registry.
; Without this define, NSIS reuses that value and skips the language selector
; for every user who upgrades.
!define MUI_LANGDLL_ALWAYSSHOW
