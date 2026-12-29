# News posts

One folder a post: `post.txt` (its words) and up to four pictures (`.jpg` or `.png`, shown in the order of
their names). `channels.json` lists the places a post goes to; a new place of the same kind is a new entry there.

**Nothing here posts by itself.** The operator reads the words and sees the pictures first. After their yes:

```
gh workflow run post-news.yml -f post=<the folder's name>
```

A release does post by itself, one line with a link to its notes (`.github/workflows/build-desktop.yml`,
"Notify chat"), at the same moment as in our own #announcements.

- `gh workflow run post-news.yml -f post=check` asks whether each place can be written to. It posts nothing.
- `-f only=discord` (an id in `channels.json`) sends to that one place, for a post the others have already.
- `node scripts/post-news.js <folder> --dry` shows what would go out, and sends nothing.
- The Telegram bot's token is the repository secret `TELEGRAM_BOT`. The operator puts it there; it is never
  in a file, a chat or a log. Without it the script says so and posts nothing there.
- Discord needs no bot: the secret `DISCORD_WEBHOOK` is the address of a webhook the operator makes for one
  channel (Edit Channel, Integrations, Webhooks). Whoever has that address can post there, so it is a secret too.
- What a post says: `docs/outreach/README.md`. News is about HumanityOS, never about a coin.
- Telegram takes 1,024 characters under a picture and 4,096 without one. A longer text goes first, by itself.
  Discord takes 2,000 a message; a longer text becomes two, cut between paragraphs.
