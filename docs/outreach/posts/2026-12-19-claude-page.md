# The Claude page: a thread for X

A thread the operator asked for on 2026-12-19 ("Write an X post for the AI page", with a screenshot
of Dev > Claude, "What Claude is doing"). Every claim was checked that day against
`src/gui/pages/dev_agents/mod.rs` (what the panel reads, its rates, read-only), the `dev_claude`
words in `data/i18n/en.json`, `web/pages/dev.html` (the website's Claude tab, which shows what a
browser can reach) and the public repository (the journal, `data/coordination/orchestrator_state.json`,
is tracked there). Each post is under X's 280 characters, links counted as 23.

His screenshot goes well with post 1; crop the Windows taskbar off it first.

### The single post he used instead (2026-12-19)

He asked for "a single post, not a thread. Simple", as the comment on a repost, with his screenshot
of the page. 263 characters, the link counted as 23:

The Claude page in HumanityOS shows what the AI agents building it are doing on my PC: each one's work in progress, their notes, the latest decisions and whether my copy of the app has the newest code. It only reads.

Free and open source: united-humanity.us

### The long post (2026-12-19)

He has an X Premium account for longer posts, and asked for this one to "also explain how other
people benefit from that". 1,762 characters. The extra claims were checked against `LICENSE`
(AGPL 3.0), CLAUDE.md's AI-optional rule (models are downloads you choose, every feature works
without one; small pieces compiled in for calls are why it says "the big models"), and the share
guard, build slot, disk guard and boot lock the panel reports.

HumanityOS has a page called Claude, and it shows something most software keeps out of sight: how it gets built.

I build HumanityOS with a team of AI agents (Claude Code), several working at once on my one PC. The Claude page reads that computer's own files and shows what each agent is doing: the folder it works in, what it last finished, what it is still changing, and the notes it leaves so the next agent can pick up where it stopped. It also shows the latest decisions and the reasons behind them, what is next on the priority list, and whether the copy of the app I launch really holds the newest code. The page only reads. It changes nothing.

How this helps people other than me:

• You can see how the software you use is made. The decisions, the reasons and every change are public on GitHub, and the website's Dev page shows them too.

• Anyone who builds HumanityOS from its source code gets the same page for their own agents. Download the code, run the app from it, and your agents' work shows up the same way.

• It keeps a computer usable while AI builds on it. Builds take turns for memory, a share of the processor is always kept free for the person at the keyboard, disk space is watched, and test runs of the game wait their turn. I use my PC for everything else while the agents work.

• It is all free to study and reuse. The page and the tools behind it are open source (AGPL), so anyone running AI agents on their own project can copy the approach.

• AI builds the app, but you never need AI to use it. Every feature that uses an AI model also works without one, and the big models are downloads you choose.

HumanityOS is one free app for your real life and a 3D space game you can walk into, with no sign-up.

united-humanity.us

The thread below was the first draft.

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
