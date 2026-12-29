# Qallap brand · هوية قلّاب

This folder is the one source for how Qallap looks. New designs, pages and releases start
from these files.

<div dir="rtl" lang="ar">

هذا المجلد هو المرجع الوحيد لشكل قلّاب. كل تصميم أو صفحة أو إصدار جديد يبدأ من هذه الملفات.

</div>

<p align="center"><img src="icon.svg" alt="Qallap icon" width="160"></p>

## The mark

A Q ring holds the head of ق, under its two dots: the ring's top ends in an arrow
pointing right, and a wavy arrow points left across its foot. It flips both ways.
Drawn from the author's picture of 29 December 2026.

| File | Use |
|---|---|
| `icon.svg` | The program icon, above 32 px |
| `icon-small.svg` | 32 px and below (heavier lines, wider gap) |
| `mark.svg` | The coloured mark alone |
| `mark-white.svg` | The mark alone, on the gradient or a dark ground |
| `symbolic.svg` | One colour, for a desktop that recolours icons |
| `logo-for-light.svg`, `logo-for-dark.svg` | The icon with the name |
| `tokens.json` | Colours and fonts, in the design tokens format |

## Colours

The mark runs from `#0561FF` through `#0398E0` to `#03C2B2`, on a `#F8FAFC` tile. The
colours below are for everything else.

| Name | Value | Use |
|---|---|---|
| blue | `#2861EC` | Start of the gradient (top left) |
| teal | `#0AA595` | End of the gradient (bottom right) |
| navy | `#1E293B` | Text |
| slate | `#F8FAFC` | Light background |
| paused | `#808080` | Tray badge while paused |

White on teal is about 3:1, enough for large marks and not for small text.

## In the bar

The icon in the Windows notification area and the Ubuntu top bar is the program icon.
Its colour says the language being typed: blue to teal for Arabic, brick red
(`#A93622` to `#D16344`) for English, grey while paused. `scripts/icon.py` draws all three.

## Type

IBM Plex Sans Arabic (OFL) for the logo, pages and posts. Inside the program, the system
font (Segoe UI) stays. The logo files hold outlines, so no font needs installing.

## Page icons and animations

- Heading icons live in `docs/media/icons/`: a white line drawing (stroke 1.8 on a 24 grid)
  on a rounded square with the gradient. One file serves light and dark pages.
- Every animation in `docs/media/` has a day file and a `-night` file (dark ground
  `#161B22`), shown with `<picture>` so the page follows the reader's theme.
- The Arabic page (`README.md`) and the English page (`README.en.md`) each have their own
  animations (`-en` for English) and download buttons (`-ar`, `-en`).

## Rules

- Keep a clear space of a quarter of the icon's width around it.
- Do not stretch, rotate or recolour the icon.
- Write the name قلّاب in Arabic and Qallap in English.

## Changing the brand

Change the files here and the program's copies (`crates/win/assets`) in one pull request, then rebuild the `.ico` with
`scripts/icon.py`. See [HANDOFF.md](HANDOFF.md).
