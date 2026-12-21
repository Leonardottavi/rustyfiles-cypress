---
source-title: Windows UAC, elevation, per-user COM and named pipe security
source-url: https://learn.microsoft.com/en-us/windows/security/application-security/application-control/user-account-control/how-it-works
source-maintainer: Microsoft Learn / MSRC
source-version-coverage: "Windows 10 and later as published; page dates 2024-02 to 2026-10, one 2006 blog"
retrieved: 2026-12-21
license: see source
raw: withheld — retrieved through a summarising web fetch, so no page file was held; the brief forbids downloading
reliability: official
---

# Elevation and named pipes

Other sources used:
- https://www.microsoft.com/en-us/msrc/windows-security-servicing-criteria
- https://learn.microsoft.com/en-us/windows/win32/com/the-com-elevation-moniker
- https://learn.microsoft.com/en-us/windows/win32/sysinfo/merged-view-of-hkey-classes-root
- https://learn.microsoft.com/en-us/archive/blogs/vistacompatteam/per-user-com-on-vista-for-elevated-token-processes (2006, historical)
- https://learn.microsoft.com/en-us/windows/win32/taskschd/security-contexts-for-running-tasks
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw
- https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights
- https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-createnamedpipew
- https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-impersonatenamedpipeclient

## UAC

- Administrators run with a filtered token by default; Explorer and its children are unelevated.
- Children inherit token and integrity level. Lower integrity cannot modify higher.
- MSRC: UAC is defense in depth, NOT a security boundary; administrator-to-kernel is not one
  either. Do not rest a security argument on a UAC prompt.
- Drag and drop does not work from a non-elevated to an elevated application.
- The COM elevation moniker is for a narrow privileged function, needs HKLM registration
  (`Elevation\Enabled=1`, `LocalizedString`), and is not a compatibility shim.
- Task Scheduler: a low-privilege process cannot register a `TASK_RUNLEVEL_HIGHEST` task; an
  elevated one can. By default the creator, Administrators and SYSTEM may run or change a task,
  until its DACL says otherwise.

## ShellExecuteEx (`runas` and other verbs)

- Initialize COM first (STA with `COINIT_DISABLE_OLE1DDE` when handlers need it).
- Never call it under the loader lock.
- Read errors with GetLastError. `ERROR_CANCELLED` means the user cancelled a prompt; that a
  refused UAC prompt reports it is an inference, not stated on the page.

## Per-user COM and elevated processes

- A process elevated through UAC does not load per-user (HKCU) COM classes; classes it needs
  must be registered in HKLM. This stops unelevated code planting a DLL for an elevated one.
- A second page states the same for admin processes with UAC disabled. The 2006 blog says any
  process above medium integrity. Sources differ on the UAC-off edge: verify on target Windows.
- Inference: a per-user (HKCU) in-process replacement does not apply inside elevated programs.

## Named pipes

- A NULL security descriptor gives full control to LocalSystem, Administrators and creator
  owner, and READ to Everyone and anonymous. Set an explicit DACL.
- Restrict to the logon SID to shut out remote users and other terminal sessions.
- `FILE_GENERIC_WRITE` includes `FILE_CREATE_PIPE_INSTANCE` (same bit as FILE_APPEND_DATA):
  grant individual rights to clients instead, or they can create server instances.
- `FILE_FLAG_FIRST_PIPE_INSTANCE`: a later instance with the flag fails ERROR_ACCESS_DENIED,
  which is how a server detects a squatted name.
- `PIPE_REJECT_REMOTE_CLIENTS` rejects remote connections; the default accepts them.
- All instances share type, access mode, instance count and timeout.
- `ImpersonateNamedPipeClient`: ALWAYS check the result. On failure the thread keeps the
  server's (possibly privileged) identity; execute no client request. It impersonates the
  context of the last message read, so read first. Pair with RevertToSelf.
- Below SecurityImpersonation the call still succeeds with a lower level (identification or
  anonymous); success alone does not prove the server can act as the client.
- `GetNamedPipeClientProcessId` returns a PID; the page documents no identity guarantee.

## Not retrieved

Client-side flags (`SECURITY_SQOS_PRESENT`, impersonation level on CreateFile) and the
manifest `requestedExecutionLevel` reference were not read.
