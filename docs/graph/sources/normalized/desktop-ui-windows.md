---
source-title: Windows accessibility design guidance (contrast themes, keyboard, text, overview, high contrast parameter)
source-url: https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes ; https://learn.microsoft.com/en-us/windows/apps/design/accessibility/keyboard-accessibility ; https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessible-text-requirements ; https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview ; https://learn.microsoft.com/en-us/windows/win32/winauto/high-contrast-parameter
source-maintainer: Microsoft
source-version-coverage: "Windows 10/11; pages updated 2025-07-16 to 2026-12-14"
retrieved: 2026-12-21
license: see source (Microsoft Learn terms)
raw: withheld — the host's fetch returns a rendering held only in the session, and no file copy was made
reliability: official
---

# Windows desktop UI: accessibility rules

Most pages describe XAML/WinUI controls, which do much of this automatically. A custom-drawn
(GPUI) UI gets none of that: each rule below is the app's own job.

## Contrast themes
- Built-in: Aquatic, Desert, Dusk, Night sky; users can edit the colours. Distinct from light/dark.
  Toggle: Left Alt + Left Shift + PrtScn.
- Win32 detection: `SystemParametersInfo(SPI_GETHIGHCONTRAST)`, test `HCF_HIGHCONTRASTON`; read at
  startup and on `WM_SYSCOLORCHANGE`; colours from `GetSysColor`.
- Pairs (never mix across pairs):
  - window background / window text
  - window background / hotlight (links only)
  - window background / gray text (disabled only)
  - highlight / highlight text (selected, hover, pressed, in progress)
  - button face / button text (interactive controls)
- DO test all four themes with the app running, including selected and hovered list rows (every
  child text and icon must flip), and add borders (2px on flyouts and dialogs) where areas sharing
  a background would merge.
- Do NOT hard-code colours in contrast mode; do NOT use gray text for secondary or hint text; do
  NOT pick system colours for looks; do NOT draw images behind text; draw icons in the text colours.
- Overlap/transparency effects reduce contrast; `SPI_GETDISABLEOVERLAPPEDCONTENT` reports the user's wish.

## Keyboard
- Every pointer-activatable function is focusable and keyboard-invokable; Space and Enter activate.
- Tab order follows visual order. Composite widgets (lists, grids, trees) are one tab stop with
  arrow keys inside; left/right collapse/expand in trees.
- F6 / Shift+F6 cycles major panes, implemented by the app; name each region.
- Accelerators and access keys for frequent commands, discoverable (tooltip, automation metadata,
  localized). Declaring the metadata does not implement the key.
- Visible focus indicator on every focusable custom control, including in contrast themes.

## Text
- 4.5:1 minimum for visible text (logos, inactive and decorative text excepted). Do NOT rely on
  contrast themes to fix a low-contrast default.
- Honour Text size (factor 1 to 2.25; large text grows less) and display scale; layouts must wrap
  without loss.
- Static text is not a tab stop and is not exposed as an editable field.
- Avoid text in images; otherwise give an equivalent name.

## Names, roles, assistive tech
- Every element needs an accessible name; report the correct role and state.
- Suggestion lists must be linked to their input in the UI Automation tree
  (`UIA_ControllerForPropertyId`) and raise selection or layout-invalidated events.
- Never rely on colour alone; pair with icon or text.
- Verify with automated checks plus manual Narrator passes; screen readers differ.
