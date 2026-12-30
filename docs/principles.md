# Principles

What Peeko promises its users, and the decisions that follow. A change that touches one of them needs a discussion first.

## Privacy and trust

- **Off until turned on.** Whatever asks the internet or another program is off by default and sends as little as possible. A new service belongs into the table in the [README](../README.md#privacy).
- **Credentials stay where they are.** The sign-in of Claude Code and Antigravity is never touched. The user's API key lives in the password store and is never logged or written to a file.
- **Notes belong to the user.** They are in a file only the user can read, are never logged, and can be deleted.
- **Private things stay private.** Titles of tracks and windows are never logged or stored, and nothing about them goes to Claude. Covers are only shown from files on the computer, never fetched.
- **Conversations of agents** are only checked for a question at the end of the last reply (`ends_with_question` in `claude.rs`). Nothing of them is stored, logged or sent.
- **Breaks need no spying.** Peeko only learns that nobody has touched anything for 5 minutes, and only while the reminders are on. The times are not stored.

## What Claude can do

- It can only bring about what is on a fixed list: `persona/actions.md` explains it and `schema` in the `chat` crate allows nothing else. Our own code checks every value (`alarms::fulfil`). An answer never becomes a command, a path or an address.
- When something fails, the user reads our words, not Claude's answer that it was done.
- **The computer:** only what `control.rs` lists, only from a chat, and only while `controls_computer` is on. Never anything that loses work or cannot be undone, such as shutting down, closing programs or deleting files. The user picks the part for a screenshot. Claude does not learn how bright, loud or quiet the computer is. Peeko can only end a Do Not Disturb it has started itself, and that one ends with Peeko (`Quiet`). The one exception to "only from a chat" is Do Not Disturb during a focus, see below.
- **Apps:** Claude says a name, and `Errand::plan` looks for it in the menu. Claude never learns what is installed or open. Such names are on a card, and `Reply::instead` keeps them out of later questions.
- **Music:** Claude can press buttons, but does not learn whether anything plays. Peeko finds out and answers for itself. It never comes out for a track, and the volume on the card is that of the app, never that of the computer.
- **Usage:** Claude can show the card with the programs that use the most, but does not learn what is on it. Nothing can be ended from there.
- **Settings:** a chat can change how Peeko looks and how lively it is (`Restyle`). Never the budget, the notes, or what may go online. It does not buy anything either.
- **The web:** a search is a request of its own (`persona/research.md`) with only the question in it: no notes, no chat, no actions, two searches at most. A page could contain instructions, so what comes from the web never goes into a later question (`LOOKED_UP`). Addresses on the card come from the search data, not from Claude's text, and `Source::new` accepts only ordinary https pages.
- **Numbers:** Claude never calculates a price. It leaves a gap and `Rates::fill` puts the result there.
- **Acts:** Claude can pick one from `SHOWS`, when asked or when it fits. Acts that announce something (weather, agents, rates, music) or bring shells (the shell, the plant) are not in it, because Peeko would claim something that did not happen. Claude is told which acts it did, so that "again" works.
- **Money:** everything that costs money counts towards the monthly budget, also answers that were of no use. The chat stops when it is used up.

## Honesty

- Exchange rates are daily reference rates. Peeko never talks as if they were live and never hints at buying or selling.
- A coin is only offered while Frankfurter has more than one source for it (`/v2/providers`), because the terms of a single source would apply to its price. Coins are a day behind currencies, so the panel shows their day separately.
- The GPU card shows load on AMD and memory on NVIDIA. With several programs at once NVML gives the load of all to one of them, and Peeko would blame the wrong one. The kernel hides programs with more rights than Peeko, and the card says that something may be missing.
- Where data comes from and how old it is always stays visible.

## Attention

- **Order of what Peeko says:** warnings about the computer, agents, weather, exchange rates, tips. Something the user has just clicked on comes right after warnings and news, a reminder of a break right before the weather. An agent can wait for hours, so once the user has read that, a tip may take its place for a moment.
- **Focus:** `Hold` in `news.rs` keeps back what can wait. The user's timers, heat, a low battery and, if wanted, a waiting agent still come. Held news does not grow old, and Peeko comes out once for all of it. Whatever new makes Peeko come out has to ask `hold` too. `Hush` in `steward.rs` also turns on Do Not Disturb, without `controls_computer`, because the user started the focus. The setting `focus_quiet` turns that off.
- **While hiding:** the little things Peeko does at the edge take no clicks. It asks whether the desktop is set to Do Not Disturb only right before one, not all the time. During a focus it reads there, almost without moving.
- **A nearly full disk is news once**, not a warning: it can stay full for weeks, and a warning would silence everything else.
- The panel never closes by itself. A click elsewhere closes it only if the user has chosen that.

## Shells

They are earned by days with Peeko. They are never sold, lost or tied to a series of days. A purchase counts only once it is written down, and a file that cannot be read is not overwritten.

## Movement

- Nothing on the screen changes at once. Every change goes through a movement.
- A click, news or the heat may cut short what Peeko does, but never abruptly.

[design/README.md](../design/README.md) has the character itself.

## Going easy on the computer

- The panel may stay open all night. What moves in it or is read often slows down or stops while `atRest` is true: Peeko sleeps and the pointer has not moved there for half a minute. That took the computer page from 5.4 % of a core to about 2 %.
- What keeps moving in the panel shares one timer (`spin` in `Panel.qml`) and stops while its page is hidden. Three fans with a timer each took 7.4 % of a core, with a shared one 5 %.
- Between two short moments of reading at the edge no timer runs.
- Network and fans are only read while the panel is open, players are heard through their signals and only asked again every few seconds while their card can be seen, and usage only while its card is open or the CPU is too hot. A sleeping graphics card is never woken.
- Only the disk of the system and that of the user's files are checked, once a minute. `statvfs` on a network drive that is gone waits forever.

## Working with other programs

- **Claude Code:** `claude -p /usage` reads the conversations of the last 7 days. systemd counts the file cache as Peeko's memory, which can then peak above 1 GB. That is not a leak.
- **Antigravity:** limits come from `agy acp` and its `/usage`, not from `agy -p`, because an answer in Google's forum (November 2026, not confirmed as official) says that apps calling the latter are not supported, and breaking the terms can cost the user their access to Antigravity. `/usage` is only sent when `agy` offers it: any other text would go to a model and use up quota. All questions share one conversation, kept in `antigravity/` in the state folder. Each takes six seconds and 270 MB, so Peeko only asks after somebody has worked with Antigravity, at a reset, or when the page is looked at.
- **Frankfurter** refuses a whole question for one unknown code. `ask` in the `rates` crate then leaves the coins out.
