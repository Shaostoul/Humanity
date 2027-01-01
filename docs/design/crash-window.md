# The crash window: why the game stopped, with a report to send or copy

Built 2026-12-31. The operator, 2026-12-30, after the graphics card stopped answering and the game was simply gone: "Can we do like a warning
popup for when things crash and why including a submit feedback button and copy for pasting button".

Code: `src/crash.rs` (why, and the text that may leave), `src/gui/pages/crash.rs` (the window), `src/base/mod.rs` `say_why` (who opens it).
Data: `data/crash_reasons.ron` (which words of the log mean which reason). Words: `crash.*` in `data/i18n/en.json`.

## What a person sees

**"Project Universe stopped unexpectedly"**, then why in a sentence, what to do, when the game was last saved, and four buttons:

- **Start again.** After two in a row also **Start with the simplest settings**, and **Go back to the version before** where an update may be the cause.
- **Send feedback** opens a box, "What were you doing?", which may stay empty, and under it the exact text that would be sent and who will see
  it. Nothing leaves the computer before Send is pressed, and nothing is ever sent by itself. Without a connection the report is kept beside
  config.json (`crash-report.json`) and offered at the next start, where it can be sent or deleted.
- **Copy** puts the same text on the clipboard, for a chat with a helper.
- **Close.**

## Who opens it

**The base service**, the moment the game's process ends with a code nobody expects: a program that died can draw nothing itself. The window comes
to the front if the game was in front, and waits in the taskbar if it was not. Where no window can be drawn, the system's own plain message box
says why and what to do. A base service that a script started opens it hidden, so no rig puts a window on anybody's screen.

**The game's next start**, over its first page, where nobody was there to see it stop: a phone, or a game started without a base service.
`crash-told.txt` beside the logs holds the time of the last crash that was said, so it is said once.

**No window** when the game closed as it should, when another program or the Task Manager ended it (exit code 1), when Ctrl+C did in a terminal, or when
Windows was signing out. Those codes are `quiet_codes` in the data file. At the next start only a panic or a lost graphics card in the log counts,
because a log that just ends may be a power cut.

**The website** has no such window: a page that fails shows its own words, and a browser tab that crashes is the browser's to speak of.

## Why: the log is the record

Nothing else is written for this, so nothing can disagree with the log. A panic writes what it said and where (`src/log_files.rs`), and the graphics
card's loss and the driver's errors are there too. The reasons of `data/crash_reasons.ron` are tried in their order against the panic's words
and the errors among the last forty lines: graphics memory, the graphics card, memory, a file of the app's own (by name). A panic that fits none is
"a mistake in our code". Anything else is "We do not know why": the window never guesses. A new reason is a few lines in that file and two
sentences in `en.json`.

## A lost graphics card saves first

When the card stops answering (its driver restarted, an update, too little power), the frame loop sees it, saves and closes, and the game ends with code
103 (`crash::CARD_LOST`), so the window opens and the start counts as one that did not end well. On 2026-12-30 it did not get that far: egui
panicked on the same frame, since a lost card gives it no room to write in, and five minutes of play were gone. That panic is now caught where egui
uploads (`src/engine/frame_ui_paint.rs`), and only when the card is known to be lost; any other panic goes on as one.

## What leaves, and what never does

Reports on the Bugs page can be read by everybody, so the text holds the version and system, when, why, what the panic said and where in the code, the
exit code, the graphics card, and the log's last forty lines. Of those, warnings and errors go through the log's cleaner
(`send_log/scrub.rs`), and of every other line only its time and the part of the program stay, because an ordinary line may hold anything, messages
from a server among them. Server addresses and the person's own names are taken out as well, and the report carries neither key nor name.

## To look at it

`just verify-tray` stops the game four ways and reads what the base service said and opened: a panic, a lost graphics card in the world, an exit code nobody
planned, and an end by another program (no window). Its way in is `{"stop_badly":"panic"}`, `"card"`, or an exit code, in the showcase request. The
window itself is drawn by `just snapshot crash_window`, in each of its states.
