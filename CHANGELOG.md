# Changelog

All notable changes to Qallab are listed here.

## [0.12.0] - pre-release

- A new icon, and the same one in the bar: blue for Arabic, brick red for
  English, grey while paused.
- The message for friends is in a box on About, to change before copying it.
- In the moving pictures the keys stay still: the count no longer pushes them
  aside, and a pressed key changes colour without moving.

## [0.11.0] - pre-release

- **Windows:** converting a selection in Notepad no longer drops or repeats
  letters: the text is pasted, and the clipboard is put back as it was.
- **Windows:** in Word, converting a selection pastes too.
- A selection whose first letter Word made a capital converts as it was typed
  ("I`h" is هذا, not ÷ذا), and curled quotes count as the keys typed.
- The shortcut's moving picture shows the three keys: =, the name, Space.
- **Windows:** the About page has no box to try things in, and its buttons are
  in the middle.
- **Ubuntu:** the links on About are in the middle.

## [0.10.0] - pre-release

- Ready-made shortcuts open in a window with a tab for each group: tick what you
  want and add it all at once.
- The button that copies the message for friends is larger, in the middle, with
  a heart and a chat mark.
- The moving pictures are twice as fast as before (one and a half times slower
  than real time).
- **Windows:** a new tab under "How to use" shows pasting each copy on a new
  line.
- **Ubuntu:** "How to use" has moving pictures.
- The salutation on the Prophet is no longer offered as a shortcut: it is
  written out in full.

## [0.9.0] - pre-release

- **Ubuntu:** a window like the Windows one, in Arabic or English: your
  shortcuts in a table, ready-made ones to pick, "How to use" with a box to try
  things in, and About. It opens from the top-bar icon, and by itself after
  installing.
- **Ubuntu:** "Start with the computer"; unticked, Qallap starts paused.
- **Ubuntu:** works with Arabic (Egypt, Iraq, Syria, Morocco, Eastern digits,
  AZERTY) and with the US and UK variants whose letters are in the usual places,
  such as US international. Before, it did nothing for their users.
- **Ubuntu:** the icon's menu opens Keyboard Settings when a layout is missing,
  and has "About Qallap".

## [0.8.0] - pre-release

- A word broken in the middle, by a keypad key or half a minute's pause, is
  left as it is: before, a double Shift converted only what came after the
  break.
- **Windows:** undoing a fix with a second double Shift now works in a program
  that is slow to change its layout.
- **Windows:** converting a selection leaves your clipboard as it was in a
  program that writes its copy twice.
- **Windows:** invisible direction marks in a pasted shortcut name are removed,
  and a name that neither layout can type is refused instead of saved.

## [0.7.1] - pre-release

- **Windows:** the installer closes a running Qallap itself, when upgrading and
  when uninstalling, and a silent upgrade starts it again.
- **Windows:** starting Qallap while it runs opens its window.
- **Windows:** closing the window, or choosing Exit, asks first if a shortcut in
  the boxes is not saved. Changing the language keeps what was typed.
- **Windows:** the keyboard stays in the box it was in after Alt+Tab.
- **Windows:** the window fits screens with a large scale, and can no longer be
  made so small that parts of it are lost.
- **Windows:** the box at the bottom suggests what the page on screen is about.
- **Windows:** screen readers hear a name for each control and are told when a
  change is saved or refused.
- **Windows:** the delete question has "Delete" and "Cancel" in the window's
  language, and Esc cancels it.
- **Windows:** the suggestions button reads the right way round in Arabic, and
  the line "Automatic" on the Keys tab is no longer cut off.

## [0.7.0] - pre-release

- **Windows:** converting a selection now reads capitals and Shift characters as
  Shift, so `[]Wh` gives جدًا and not جدصا. Text wholly in capitals is still
  read as typed with Caps Lock on.
- **Windows:** in Notepad, text is now typed one character at a time, as the
  Notepad of Windows 11 loses or repeats characters sent together. A long text
  takes visibly longer there.
- **Windows:** the Keys tab also changes the pause key and the three paste keys,
  and restores the original keys.
- **Windows:** "How to use" is the first tab, and the one a new window opens at.
  The window opens in the middle of the screen. Its pictures move three times
  more slowly.
- **Windows:** "About" carries the slogan in both languages, and a button that
  copies a message for sharing Qallap, with the direct download link.
- **Windows:** the suggestions button has a row of its own on the Shortcuts tab.

## [0.6.0] - pre-release

- **Windows:** "Suggestions…" on the Shortcuts tab adds ready shortcuts:
  greetings, mail, Claude commands and common programs. The lists are fixed;
  nothing you type is looked at, and no shortcut is replaced.
- A shortcut whose name starts with `@` also works stuck to what is before it:
  `someone=@g` then Space gives `someone@gmail.com`.
- **Windows:** the "About" tab gives the address qallap.app@gmail.com, with
  buttons that copy it and open the feedback page.
- **Windows:** the Keys tab's automatic choice names the keys it means.
- **Windows:** a password shown in letters (the eye button) is left alone: a
  one-line box labelled as a password, or seen holding one, counts as a password
  field.
- A shortcut is now called a shortcut everywhere: `=shortcut` then Space, not
  `=name`.

## [0.5.0] - pre-release

- **Windows:** a "Keys" tab chooses the gesture that fixes the last word and, on
  its own, the one that converts a selection: Shift or Ctrl twice, Ctrl + Shift,
  Alt + Shift, an F key, Pause, Scroll Lock, or a combination with Ctrl or Alt.
  The settings file takes the same as `trigger` and `selection-trigger`. The
  keys on Ubuntu cannot be changed yet.

## [0.4.0] - pre-release

- A new program icon: a Q ring holding the head of ق, crossed by a two-headed
  arrow, on blue to teal. The tray icon takes the same blue to teal.
- **Windows:** the Shortcuts tab of "How to use" now says first that a shortcut
  starts with `=`.
- **Windows:** the installer has a box, ticked on a first install, that starts
  Qallap with Windows. The window has an "About" tab, which the menu's item now
  opens.
- **Ubuntu:** shortcuts: `=shortcut` then Space types the text from
  `~/.config/qallap/shortcuts.txt`, in the format of Windows, and a double Shift
  at once puts back what was typed.

## [0.3.1] - pre-release

- **Windows:** Ctrl with a double Shift converts the selection at the second tap,
  without waiting for you to let go of Ctrl.
- **Ubuntu:** Ctrl with a double Shift now converts the selected text, the same way.
  In Firefox, select with the mouse or with Shift and the arrows: it tells the
  system nothing of a selection made with Ctrl + A.

## [0.3.0] - pre-release

- **Ubuntu 26.04 (GNOME 50, Wayland), first stage:** a GNOME extension that fixes
  the last word with a double Shift, undoes it, and can be paused. Shortcuts,
  selections, paste history and the window are not in it yet.
- **Windows:** "How to use" has a tab for each feature, with a small moving
  picture, and opens after an update too.
- **Windows:** a warning about the five-Shift Sticky Keys question, with a button
  that turns that shortcut off and back on.
- In terminals, a word or shortcut with Arabic vowel marks is left as it is: some
  shells erase a letter and its mark together, which took away text before it.

- **Windows:** fixes from a review: held keys keep their order through
  interruptions, long shortcuts and selections get the time they need, no copy
  keys are pressed for a request nobody waits for, an unreadable settings file
  keeps the settings in force, a slow password check is asked again, and `ignore`
  understands more of what people write.

Not yet tried by hand on Windows or on Ubuntu: try it on unimportant text first.
Windows will warn before running it, since it is not signed yet.

## [0.2.3] - pre-release

- A new program icon, drawn from the author's sketch: ق and Q in one face, with
  simpler drawings for small sizes. The tray icon is unchanged.

Windows will warn before running it, since it is not signed yet.

## [0.2.2] - pre-release

- A new program icon, ق and Q turning into each other, for the program file,
  its window and the installer. The tray icon is unchanged.
- The program file carries its name and version.

Windows will warn before running it, since it is not signed yet.

## [0.2.1] - pre-release

- "How to use" explains each feature step by step, with examples, and scrolls.
- The label above the try box names the gesture you have set.
- The project is now at github.com/ahmadramaddann/qallap.

Windows will warn before running it, since it is not signed yet.

## [0.2.0] - pre-release

- New name: **Qallap** (the Arabic name stays قلّاب).
- A window for shortcuts: see what you type and what you get, add, change and
  delete them, and try them in a box.
- A short "How to use" page in Arabic and English, shown on the first start.
- The tray icon is a circle showing ق or Q for the language you are typing in.
- A new shortcuts file has examples that work at once.
- Upgrading from 0.1.0 keeps your shortcuts and settings.

Not yet tested by hand on Windows: try it on unimportant text first. This
release is not signed, so Windows will warn before running it.

## [0.1.0] - pre-release

First version.

- Double Shift fixes the last word and switches layout; again to undo.
- Ctrl + double Shift converts the selected text.
- `=shortcut` then Space expands a shortcut from your own file.
- Ctrl + Alt + V pastes recent copies, kept in memory only: cycle, add, add on a
  new line, Esc to take it back.
- Arabic 101, 102 and 102 AZERTY with English, including lam-alef (لا).
- Tray menu in Arabic and English; settings in a text file.
- No network: no networking library, checked on every build.

This release is not signed yet, so Windows will warn before running it. Check
the file against `SHA256SUMS`.
