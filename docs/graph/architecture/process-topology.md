# Process topology on Windows

Owner: `subsystem.process-boundaries`. Read from source on 2026-12-21; nothing was run. Messages and
frames of each channel are in [`../api/local-ipc.md`](../api/local-ipc.md); why a boundary is trusted
is in `crosscut.trust-boundaries`.

```mermaid
flowchart LR
  subgraph user["Signed-in user, normal rights"]
    main["rustyfiles.exe<br/>main window"]
    dock["rustyfiles.exe --dock / --shell<br/>dock, desktop, switcher"]
    look["rustyfiles.exe --directlook"]
    pick["rustyfiles.exe --pick"]
    helpers["rustyfiles.exe helper modes<br/>thumbnails, converters"]
    guard["rustyfiles-shellguard.exe"]
    explorer["explorer.exe"]
    addon["add-on programs"]
  end
  subgraph host["Any other program"]
    dll["rustyfiles_dialog.dll"]
  end
  subgraph admin["Administrator, Program Files copy"]
    elevated["rustyfiles-elevated.exe serve"]
  end
  main -- "starts, stops" --> dock
  main -- "pipe" --> look
  main -- "stdin/stdout" --> helpers
  main -- "starts" --> addon
  main -- "scheduled task, then pipe" --> elevated
  dll -- "starts, pick pipe" --> pick
  guard -- "starts and watches (shell mode)" --> dock
  guard -- "watches (beside Explorer)" --> dock
  guard -- "brings back" --> explorer
  dock -- "search pipe, instance pipe" --> main
```

## Who starts whom

| Process | Started by | Ends when |
|---|---|---|
| main | the user, a shortcut, a folder verb, the sign-in task | the user quits; may stay in the background |
| dock / shell host | the main program (`dock/control.rs`), or the guard in shell mode | its switch is turned off, or exit code 78 |
| DirectLook | the main program, or `directlook.exe` | its own setting |
| picker | the dialog DLL, one per request | the pick is answered |
| shell guard | Winlogon in shell mode; the dock process beside Explorer | Explorer is given back |
| elevated helper | the app runs the scheduled task | idle for 60 s |
| `rustyfiles-launcher.exe` | shortcuts to the install root | at once, after `Update.exe start` |

## Points a diagram hides

- The dock and the shell host are one process kind with two flags.
- The dialog DLL runs with the rights and the bitness of its host. Administrator and 32-bit programs
  never load it.
- Installing the helper is the one step that asks for administrator rights; running it later does not
  ask.
- The Store edition starts through `rustyfiles-open.exe`, which lives outside the package.

## Not recorded

Which of these paths ran on a real Windows without Explorer, and any process the add-ons start
themselves.
