# If someone gets at what your server keeps: a breach plan

**Who reads this:** the person responsible for a HumanityOS server (the one named under Server
Settings > Who runs this server). Written 30 November 2026 for a server that serves a village in
the Philippines, on a machine in the Philippines or rented in Singapore, but most of it fits any
server.

**This is not legal advice.** It follows the dated findings of 30 November 2026, which quote the
laws and the regulators' own guidance:
[`2026-11-30-philippines-data-privacy-act.md`](../reference/findings/2026-11-30-philippines-data-privacy-act.md)
and [`2026-11-30-singapore-pdpa-hosting.md`](../reference/findings/2026-11-30-singapore-pdpa-hosting.md).
Where they leave a question open, so does this page.

**Checked against the code 2026-12-16:** the places in the app this page sends you to (Server
Settings: Who runs this server, Members, Every admin action and its Admin log, Alert channels,
System health), the `/unmod` command and `data/backup.key` are as it says.

## What counts as a breach

Someone who should not have it got, changed or destroyed personal information your server keeps.
For a HumanityOS server that usually means one of these:

- the server machine itself (someone logged in who should not have);
- the database file, `relay.db` (with its `-wal` file), or a copy of it;
- the backups **and** `data/backup.key` together (backups are sealed with that key: a backup taken
  without the key cannot be read);
- an admin's or the owner's key (their recovery phrase), used to act as them;
- the web server's logs (they hold visitors' internet addresses for about 3 days).

What the server keeps, and for how long, is on its own privacy page (`/privacy`) and in
[`docs/design/privacy-notice.md`](../design/privacy-notice.md).

**What a breach cannot reach**, because of how the software is built: private messages and files
sent in them are sealed on the sender's device, and the server has no key to open them; the private
message mailbox has no sender column; the database holds no internet addresses; settings sync and
vault backups are sealed by each person's own app. Say this plainly when you tell people, and do
not say more than is true: names, profiles, public rooms, keys and roles are readable to whoever
has the database.

## 1. Notice it

Signs worth checking, from the app first (no terminal needed):

- **Server Settings > ADMIN > Every admin action > Admin log**: changes nobody on your team made.
  Since 2026-12-18 it also holds every kick, ban and mute and their undoing (typed in chat, from a
  profile or in a report's decision) and the typed `/verify`, `/unverify` and `/donor`: a burst of
  them nobody on your team did is a sign too.
- **Server Settings > Members**: an admin or moderator you did not appoint.
- **Your alert channels** (Server Settings > ADMIN > Alert channels) and **System health**.

And on the machine, if you can reach it: `last` and `/var/log/auth.log` (logins), `journalctl -u
humanity-relay --since "2 days ago"` (the relay's log), and files in `/opt/Humanity/data` or
`backups/` that changed when nobody was working on the server.

**Never point the `sqlite3` tool at the live `relay.db`**, even to look: on 2026-11-22 a read-only
query deleted the live log files of two running servers. Copy `relay.db` and its `-wal` to another
folder and look at the copy ([`docs/ai/storage.md`](../ai/storage.md)).

## 2. Stop it getting worse (the first hour)

1. **Write down the time you found it** and what you saw. Keep a plain log from now on: what you
   did, when, and why. You will need it for every notice below.
2. **Shut the door that was used.** A stolen login: change the machine's SSH keys and passwords,
   and your hosting account's password. A stolen admin key: take that person's role away (Server
   Settings > Members, or `/unmod`); if it was the owner's key, hand ownership to a new key from a
   device you trust. A leaked `API_SECRET`: rotate it ([`docs/INCIDENT-PLAYBOOK.md`](../INCIDENT-PLAYBOOK.md),
   "Leaked API_SECRET").
3. **If you cannot tell how they got in, take the server off the internet** (stop nginx, or the
   relay) until you can. People lose the chat for a while; that is better than losing more.
4. **Keep the evidence.** Copy the logs (`journalctl -u humanity-relay > relay-log.txt`, the nginx
   logs, `auth.log`) somewhere safe before they rotate away (the web server's logs go after about
   3 days). Do not wipe and rebuild the machine before you have copied them.
5. **If the backup key went too**, make a new `data/backup.key` only after you have a restore you
   trust, because old backups are sealed with the old key.

## 3. Decide whether the law says to tell anyone

Two laws, two tests. A server rented in Singapore that serves people in the Philippines may have
to meet both (the findings explain why). If you are unsure, assume it must.

### The Philippines: the Data Privacy Act, Section 20(f)

Tell the **National Privacy Commission** and **the people affected**, **promptly**, when:

- sensitive personal information, or information that could be used for identity fraud, is
  "reasonably believed to have been acquired by an unauthorized person", and
- that is "likely to give rise to a real risk of serious harm" to someone.

The notice must "at least describe the nature of the breach, the sensitive personal information
possibly involved, and the measures taken by the entity to address the breach."

**The exact number of hours is not settled here.** The Act says "promptly". The Commission's
Implementing Rules set a deadline in hours, but nobody has been able to read them for this project
yet (the Commission's website refused automated reading on 30 November 2026). Until someone reads
them in a browser and writes the number into a dated finding, treat "promptly" as **the same day
you know enough to describe it**, and do not wait for the full picture. Hiding a breach is itself a
crime under the Act (Section 30).

Health, religion, political opinions and similar details are sensitive personal information under
the Act. People do write about these in public rooms, so a copy of the database can hold them.

### Singapore: the PDPA, as the PDPC's own guidance states it

- **Assess** whether the breach is notifiable, generally within 30 calendar days of learning of it
  (guidelines 20.4). Do it much faster if you can.
- If it affects **500 or more people**, it is notifiable to the PDPC, whatever was taken (20.20).
- Once you decide it is notifiable, tell the **PDPC "as soon as practicable, but in any case, no
  later than three (3) calendar days"** (20.22), and the affected people as soon as practicable, at
  the same time or after.
- Responsibility stays with the organisation running the server, even when a named person handles
  it (21.3).

### Everyone else

If the server is somewhere else, look up that country's rule before you need it, and write it down
here or in a dated finding. A breach the law does not require you to report is still worth telling
the people affected: they may want to change their recovery phrase or stop posting something.

## 4. Tell people

- **The regulator(s)**: the National Privacy Commission (https://privacy.gov.ph) and, for a
  Singapore server, the PDPC (https://www.pdpc.gov.sg). Use their own forms; say what happened,
  what information was involved, how many people, and what you have done.
- **The people affected**: a pinned message in the server's main room, the same words on the
  privacy page's section (change what you said under Who runs this server if the contact changed),
  and a private message to each person you know was affected. Plain words: what happened, what was
  and was not reachable (sealed messages were not), what you did, what they should do (for a stolen
  recovery phrase, [`docs/INCIDENT-PLAYBOOK.md`](../INCIDENT-PLAYBOOK.md), "Stolen recovery
  phrase"), and how to reach you.
- **Your hosting company**, if their machine was the way in.
- **The HumanityOS project**, if the way in was a fault in the software: open a private security
  advisory on the GitHub repository, so other servers can be fixed before the fault is public.

## 5. Afterwards

- Write down what happened, the times, what you told whom and when, and what you changed. Keep it:
  the Philippine Act asks you to be able to show your security measures (Section 20), and a
  regulator may ask.
- Fix the cause before the server goes back online.
- If the server's privacy page promised something that turned out untrue, change it.

## Questions still open (for a lawyer)

- The Philippine deadline in hours (the Implementing Rules), and whether a volunteer server must
  name a data protection officer to the Commission.
- Whether the Philippine Act reaches a server in Singapore run from abroad (Section 6).
- Whether a public key and a chosen name, with no other details, are "personal information"
  (most likely yes, in a small village).

Not legal advice. When a lawyer answers, put the answer in a dated finding and change this page.
