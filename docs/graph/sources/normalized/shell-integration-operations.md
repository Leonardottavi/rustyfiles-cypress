---
source-title: IFileOperation, Common Item Dialog and shortcut menu verbs
source-url: https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ifileoperation
source-maintainer: Microsoft Learn
source-version-coverage: "Windows Vista and later, per-flag minimums noted; page dates 2024-02 to 2026-07"
retrieved: 2026-12-21
license: see source
raw: withheld — retrieved through a summarising web fetch, so no page file was held; the brief forbids downloading
reliability: official
---

# File operations, file dialogs, verbs

Other sources used (under https://learn.microsoft.com/en-us/windows/win32/):
- api/shobjidl_core/nf-shobjidl_core-ifileoperation-setoperationflags
- api/shobjidl_core/nf-shobjidl_core-ifileoperation-performoperations
- shell/common-file-dialog
- shell/context-menu-handlers

## IFileOperation

- STA only. It is not usable from the MTA.
- Order: optional Advise, Set* (flags, owner window), queue items, then PerformOperations.
  Nothing happens before PerformOperations.
- PerformOperations can return success although the user cancelled: always call
  `GetAnyOperationsAborted` too (operations can also be stopped silently by the system).
- Default flags if never set: `FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR`. Calling
  SetOperationFlags replaces them, so re-include what is wanted.

### Flags with data-loss or UI consequences

| Flag | Effect |
|---|---|
| `FOF_NOCONFIRMATION` | answers "Yes to All" to every dialog |
| `FOF_NOERRORUI` | without EARLYFAILURE, errors are treated as Ignore/Continue and the rest runs on |
| `FOFX_EARLYFAILURE` | with NOERRORUI, stop the whole batch at the first error |
| `FOFX_ADDUNDORECORD` (Win 8) | preferred over `FOF_ALLOWUNDO` for user-invoked operations |
| `FOFX_RECYCLEONDELETE` (Win 8) | delete goes to the Recycle Bin |
| `FOF_WANTNUKEWARNING` | warn when a delete will destroy instead of recycle |
| `FOF_RENAMEONCOLLISION` | new name on collision; `FOFX_PRESERVEFILEEXTENSIONS` keeps the extension |
| `FOFX_KEEPNEWERFILE` | silently keeps the newer item on collision |
| `FOFX_SHOWELEVATIONPROMPT` | show UAC even though error UI is off |
| `FOFX_REQUIREELEVATION` (Vista SP1) | elevation is expected; skip the confirmation dialog |
| `FOFX_NOCOPYHOOKS` | bypass copy hooks |
| `FOFX_MOVEACLSACROSSVOLUMES` | keep source ACLs on a cross-volume move |

- `FOF_SILENT` only hides the progress dialog. Junctions are not entered unless
  `FOFX_NOSKIPJUNCTIONS`. Undo state is held by explorer.exe: inference, undo depends on it
  running, which matters when another program is the shell.

## Common Item Dialog

- CoInitializeEx first (STA on UI threads); create `CLSID_FileOpenDialog`/`FileSaveDialog` with
  `CLSCTX_INPROC_SERVER`. The dialog therefore runs inside the calling process.
- Hosts may use IFileDialog, IFileOpenDialog/IFileSaveDialog, IFileDialogCustomize,
  IOleWindow (from OnFileOk), IFileDialogEvents and IFileDialogControlEvents. A stand-in must
  answer the interfaces its hosts query for.
- Defaults: Open = PATHMUSTEXIST | FILEMUSTEXIST | NOCHANGEDIR; Save = OVERWRITEPROMPT |
  NOREADONLYRETURN | PATHMUSTEXIST | NOCHANGEDIR.
- `Show` returns `HRESULT_FROM_WIN32(ERROR_CANCELLED)` on cancel. `OnFileOk` returning S_FALSE
  keeps the dialog open. Add controls only before Show. File type index is 1-based.
- The legacy GetOpenFileName family is marked not for new applications.
- Replacing the dialog is not covered by this page or any page read; it is unsupported
  territory as far as these sources go.

## Verbs and context menus

- Shortcut menu handlers can load into Explorer or third-party processes and can damage them.
- Prefer static registry verbs; use COM code only where static methods are insufficient.
- Verb choice order: default verb, first in the specified order, Open, Open With.
- DDE is deprecated; use IDropTarget. IExplorerCommand is in-process only.
- Per-user verbs under `HKCU\Software\Classes` need no elevation.
- Item limits: Document verbs 15; Player verbs 100 (legacy) or unlimited (COM).
