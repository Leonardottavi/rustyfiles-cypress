# Windows platform: the standard and this project's stance

Read statically on 2026-12-21. File operations, the dialog contract and shell replacement are in
[shell-integration.md](shell-integration.md).

## The standard

From Microsoft's pages on [COM, in-process DLLs and DLL loading](../sources/normalized/windows-platform-com-dll.md)
and on [elevation and pipes](../sources/normalized/windows-platform-elevation-pipes.md).

1. **DllMain** stays close to empty: no DLL loading, COM, registry, threads or waits.
2. **In-process DLLs** load into any program that shows a file dialog. Keep them light. `DllCanUnloadNow`
   returns `S_FALSE` while any object lives.
3. **Apartments.** An STA thread pumps messages and is never blocked by a plain wait. Each successful
   `CoInitializeEx` has one `CoUninitialize`. An in-process server does not initialize COM.
4. **DLL loading.** Use full paths, `LOAD_LIBRARY_SEARCH_*` or `SetDefaultDllDirectories`. In an elevated
   process a planted DLL gives away the elevation.
5. **UAC is not a security boundary.** An elevated process does not load per-user COM classes.
6. **Named pipes.** Set an explicit descriptor (the default lets Everyone read), refuse remote clients,
   claim the first instance to detect a squatted name. Always check `ImpersonateNamedPipeClient`, and
   revert.

## Where this project stands

| Point | Stance | Evidence |
|---|---|---|
| 1 DllMain | met: the dialog DLL defines none | `crates/rf-dialog/src/lib.rs` |
| 2 unloading | met: it never allows unloading | `lib.rs:1484` |
| 3 apartments | shell calls go to pumped STA threads; the DLL registers as `Apartment` and its non-test code does not initialize COM (from the search, not a call-graph check) | `crates/rf-win/src/sta.rs`, `crates/rf-win/src/dialog_reg.rs:30` |
| 3 balanced calls | not matched one to one: 46 lines initialize COM or OLE, 11 uninitialize; which matter was not checked | search over `crates/*/src` |
| 4 DLL loading | bare names for system DLLs; no `SetDefaultDllDirectories` found | `rf-dialog/src/lib.rs:67`, `rf-win/src/network.rs:141`, `menu_theme.rs:53`, `preview_host.rs:549` |
| 6 helper pipe | descriptor, first instance, no remote clients, one instance; client impersonated, checked, reverted; the app connects at identification level only | `crates/rf-elevate/src/win.rs:917`, `:328`, `:1047` |
| 6 dialog pipe | first instance, no remote clients, one instance, peer program checked; default descriptor | `crates/rf-dialog/src/ipc.rs:236`, `:274` |
| 6 single-instance pipe | first instance and no remote clients; the sender checks the server's account; default descriptor | `crates/rf-win/src/single_instance.rs:438`, `:209` |
| 6 hand-over pipe | no remote clients; the sender checks the server's account; default descriptor, no first-instance flag | `crates/rf-win/src/handover.rs:411`, `:509` |
| 6 state pipe | explicit descriptor, no remote clients; no first-instance flag | `crates/rf-win/src/statepipe.rs:63` |

## Departures

From static reading, not reproduced; none has a recorded reason unless one is given.

- **A panic in the dialog DLL ends the host program**, because the release build aborts.
- **`comdlg32.dll` is loaded by bare name** inside other programs. Whether that is acceptable is an open
  question for `agent.security`.
- **Two pipes, hand-over and state, do not claim the first instance**, and three use the default descriptor,
  which lets Everyone read. On the hand-over and single-instance pipes `server_is_this_user` refuses a server
  of another account before anything is sent. It does not tell apart another program of the same user. What
  such a program could gain was not assessed.

## What was not measured

Whether every shell call reaches the right thread; the helper's DLL loading; ARM64 behaviour; behaviour with UAC turned off, where Microsoft's own pages differ.
