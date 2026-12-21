---
source-title: Windows COM apartments, in-process servers and DLL rules
source-url: https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-best-practices
source-maintainer: Microsoft Learn
source-version-coverage: "Win32 documentation, unversioned; page dates 2024-02 to 2026-07"
retrieved: 2026-12-21
license: see source
raw: withheld — retrieved through a summarising web fetch, so no page file was held; the brief forbids downloading
reliability: official
---

# COM, in-process DLLs, DLL loading

Other sources used (all under https://learn.microsoft.com/en-us/windows/):
- win32/dlls/dynamic-link-library-security
- win32/shell/shell-and-managed-code
- win32/com/single-threaded-apartments
- win32/com/in-process-server-threading-issues
- win32/api/combaseapi/nf-combaseapi-coinitializeex
- win32/api/combaseapi/nf-combaseapi-dllcanunloadnow

## DllMain (runs under the loader lock)

Never, directly or indirectly: LoadLibrary(Ex); CoInitializeEx; registry calls; CreateProcess;
CreateThread (risky) or ExitThread; wait on or synchronize with threads; take a lock whose owner
may want the loader lock; shell or known-folder APIs; User32 or Gdi32; CRT memory functions if
the CRT may be uninitialized; managed code. Keep it close to an empty stub and initialize lazily.
At process exit, other threads are already gone: do not synchronize; flush only persistent state.

## In-process extensions

- They load into any process that touches the Shell namespace, including every file dialog.
- A heavy or conflicting runtime harms hosts. Managed (.NET) in-process Explorer extensions are
  explicitly unsupported.
- A runtime that stays loaded after the extension unloads is unsuitable.
- Where the extension point allows it, out-of-process is the safer form.

## Apartments

- STA: each object lives on one thread; marshal every pointer that crosses apartments; the thread
  needs a message loop (GetMessage/DispatchMessage, or MsgWaitForMultipleObjects when waiting).
- Do not block an STA with a plain wait; calls into it stall and can deadlock.
- An STA object can be re-entered when a method pumps messages or makes an outgoing call.
- Each successful CoInitializeEx, including S_FALSE, needs one CoUninitialize. A mode mismatch
  returns RPC_E_CHANGED_MODE (and that call is not balanced). Omitted flag means MTA.
- OleInitialize is STA; an MTA thread cannot use what it enables.
- An in-process server never initializes COM itself; it declares `ThreadingModel` under
  `InprocServer32`. Missing value means the legacy single-thread model.
- `Apartment`: objects are used on their creating thread, but DllGetClassObject and
  DllCanUnloadNow may be called from several apartments at once and must be thread-safe.
- `Both`: the object does its own synchronization and is still marshaled between apartments.

## DllGetClassObject / DllCanUnloadNow

- A class-object DLL exports both. `DllCanUnloadNow` returns S_FALSE while any reference to an
  object the DLL manages exists, and must not allow unload while its code is still executing.

## DLL loading safety

- Use fully qualified paths with LoadLibrary, LoadLibraryEx, CreateProcess, ShellExecute.
- Use `LOAD_LIBRARY_SEARCH_*` flags or `SetDefaultDllDirectories`; `SetDllDirectory("")` early
  removes the current directory (process-wide).
- A preloading attack against an elevated process may give local privilege elevation.
- Do not use SearchPath to find a DLL, and do not infer the OS version from a LoadLibrary result.

## Project observations (from source, not upstream)

- `crates/rf-dialog` is a class-object DLL registered per user with `ThreadingModel=Apartment`
  (`crates/rf-win/src/dialog_reg.rs`); it loads Windows' `comdlg32.dll` by bare name
  (`crates/rf-dialog/src/lib.rs`). `comdlg32` is a system library; whether the bare name is
  acceptable here is a question for `security`, not settled by these sources.
