---
source-title: WCAG 2.2 and WCAG2ICT (WCAG applied to non-web software)
source-url: https://www.w3.org/TR/WCAG22/ ; https://www.w3.org/TR/wcag2ict-22/
source-maintainer: W3C Accessibility Guidelines Working Group
source-version-coverage: "WCAG 2.2 Recommendation of 2024-12-12; WCAG2ICT Group Note of 2025-12-11"
retrieved: 2026-12-21
license: W3C Document License (see source)
raw: withheld — the host's fetch returns a processed rendering, so no byte-level copy exists
reliability: official
---

# WCAG 2.2 for desktop software

## Status
WCAG 2.2 is normative for web content. WCAG2ICT is an informative Note: it says how to read the
A/AA criteria for software ("web page" becomes "software program"; the whole program is the unit).
Whether any regulation requires conformance was not researched here.

## Units
No CSS pixel in native software: on Windows read it as the effective pixel (epx).

## Thresholds to design against (Level A/AA)
| SC | Requirement |
|---|---|
| 1.4.3 | Text 4.5:1; large text 3:1 |
| 1.4.11 | Components, states and needed graphics 3:1 against adjacent colours; custom styling counts |
| 1.4.10 | Reflow at 320 wide / 256 high; 2-D content (tables, toolbars, maps) may scroll; else nearest size |
| 1.4.12 | Survive line height 1.5x, paragraph 2x, letter 0.12x, word 0.16x font size (WCAG text) |
| 2.1.1 | Everything works from the keyboard, without timing demands |
| 2.3.1 | No more than three flashes per second |
| 2.4.7 | Visible focus indicator |
| 2.4.11 | Focused element not entirely hidden by app content |
| 2.5.7 | Every drag has a single-pointer non-drag alternative unless essential |
| 2.5.8 | Targets 24x24 epx, or enough spacing (24 circle), an equivalent control, inline, platform-sized, or essential |
| 4.1.2 | Custom components expose name, role, value through platform accessibility services |
| 4.1.3 | Status messages exposed to assistive tech without moving focus |

## Software-specific readings
- 4.1.1 (Parsing) is removed in 2.2.
- 2.4.1, 2.4.5, 3.2.3, 3.2.4 apply only to a "set of software programs", which is rare.
- 1.4.4 Resize Text: may rely on platform text scaling where it does not reach 200% for all text.
- A keyboard/pointer alternative to drag and drop is required by 2.5.7 and 2.1.1 (for example move
  or copy commands).

## Not retrieved
Level AAA, the remaining success criteria, and WCAG2ICT's closed-functionality appendix.
