# The Claude page: a thread for X

A thread the operator asked for on 2026-12-19 ("Write an X post for the AI page", with a screenshot
of Dev > Claude, "What Claude is doing"). Every claim was checked that day against
`src/gui/pages/dev_agents/mod.rs` (what the panel reads, its rates, read-only), the `dev_claude`
words in `data/i18n/en.json`, `web/pages/dev.html` (the website's Claude tab, which shows what a
browser can reach) and the public repository (the journal, `data/coordination/orchestrator_state.json`,
is tracked there). Each post is under X's 280 characters, links counted as 23.

His screenshot goes well with post 1; crop the Windows taskbar off it first.

### Post 1

HumanityOS is built in the open by one person working with a team of AI agents (Claude Code), several at once. So the app has a page that shows what they are doing, read straight from the computer they work on. 🧵

### Post 2

Each agent works in a folder of its own. The page lists every one: what it last committed, what it is still changing, whether it is still running, and the notes it leaves so the next one can pick up its work.

### Post 3

It also shows the latest decisions and why they were made, what is next on the priority list, and whether the copy of the app on the taskbar really holds the newest code, not just the newest version number.

### Post 4

And it shows the guards that keep the computer usable for the human: a share of the processor always kept free, builds taking turns for memory, a check on disk space, test boots of the game taking turns.

### Post 5

The page only reads. It changes nothing, and it reads only while it is open.

The decisions, the reasons and every change are public on GitHub, and the website's Dev page shows what a browser can reach.

united-humanity.us/dev
Free and open source, with no sign-up.
