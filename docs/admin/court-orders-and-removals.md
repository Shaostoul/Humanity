# Court orders, preservation orders and removal notices: how your server answers

**Who reads this:** the person responsible for a HumanityOS server (the one named under Server
Settings > Who runs this server, whose contact address the rules page gives for legal notices).
Written 30 November 2026 for a server that serves a village in the Philippines; most of it fits any
server.

**This is not legal advice.** It follows the dated findings of 30 November 2026, which quote the
laws: [`2026-11-30-philippines-cybercrime-act-preservation.md`](../reference/findings/2026-11-30-philippines-cybercrime-act-preservation.md)
(Republic Act 10175, the Supreme Court's Disini decision, and Republic Act 11930) and
[`2026-11-30-philippines-registration-and-encryption.md`](../reference/findings/2026-11-30-philippines-registration-and-encryption.md).
When a real order arrives, talk to a lawyer before you answer it, unless it is a 24-hour removal
notice (below), which you act on first.

**Checked against the code 2026-12-16:** the table's numbers that the code sets are as it says:
the private-message mailbox's 30 days by default (`dm_mailbox_ttl_days`), the relay's own backup
every 6 hours keeping 5 and the hand-made ones keeping 10 (`src/relay/mod.rs`,
`src/relay/storage/backups.rs`), and the 14-day system log a new server gets from
`scripts/provision-vps.sh`. What the live servers hold today was not re-checked from here.

## Who decides

**The person responsible for the server decides, and answers.** Admins and moderators can remove
things, but an order or a notice is addressed to the server, and the person named on its privacy
page is the one a court or a regulator will hold to it. Agree in advance who covers when that
person is away, and write the name here.

Keep every order and notice, and a note of what you did and when, in one safe place. A
**preservation order must be kept confidential** (RA 10175, Section 13: "The service provider
ordered to preserve computer data shall keep confidential the order and its compliance"): do not
announce it in the chat, and do not tell the person it is about.

## What the server holds, and what it cannot open

Say this truthfully when asked. Never promise people that nothing can ever be handed over; promise
only what is true, that private messages are sealed so the server cannot read them.

| It holds, readable | It holds, but cannot open | It does not hold |
|---|---|---|
| Each person's public key, chosen name, role, when they joined | Private messages (sealed on the sender's device; kept at most the mailbox's days, 30 by default) | Phone numbers, real names, emails, passwords: HumanityOS never asks for them |
| Profiles, messages in rooms, reactions, files shared in rooms and on the Files page | Files sent in private messages and in groups | Internet addresses in its database |
| Each group's name, who is in it, and who wrote when, copied to every server it is linked with ([BUG-468](../BUGS.md)) | What is said in groups (sealed, with no end date: deleted only when the writer, or the person who started the group, erases their account here) | |
| Reports, bans, bug reports, the admin log | Each person's settings sync and vault backup | Anything about people from other websites |
| The relay's log: what happened and when, never who (since 2026-12-08 no key, name or internet address; a refusal that keeps coming from one place carries a tag that changes every day and cannot be turned back into the address; one exception, a move in the game world no honest app makes, names the first 16 characters of that player's key). Kept 14 days on united-humanity.us (since 2026-12-09; `scripts/provision-vps.sh` gives every new server the same limit), so lines written before 2026-12-08, which name keys and names, are gone by 2026-12-23 | Hidden-and-kept copies (sealed to the owner: only the owner's own device can open them) | |
| The web server's log: visitors' internet addresses, about 3 days on a server set up the standard way | | |
| Copies of all of the above in its backups, sealed under the server's own key, so whoever runs the server can open them. On united-humanity.us: the relay's own, every 6 hours (the newest 5 kept); the server's 30-minute timer (the newest 15); the continuous backup (72 hours); the pull to the operator's computer (about 15 days); and backups an admin makes by hand (the newest 10, with no age limit) | The sealed messages and files in those copies stay sealed there too | |

The mobile network knows which phone connected (in the Philippines every SIM card is registered,
RA 11934); the server does not. A court that wants to know who a phone belongs to asks the network,
not you.

## A removal notice: child sexual abuse material (24 hours)

Republic Act 11930, Section 9(a)(3), asks an internet intermediary to "Immediately block access to,
remove or take down" child sexual abuse or exploitation material "within twenty-four (24) hours from
receipt of notice from a competent authority or notice containing sufficient information to
identify the content and its source". Whether a free volunteer server is an "internet intermediary"
is a lawyer's question; act as though it is.

1. **The same day, within 24 hours of the notice arriving:** find the item. For a post or a file in
   a room, use **Hide and keep** on a report about it (a moderator can; it takes the post and its
   files out of every view at once and keeps one copy sealed to the owner for a year, for the
   authorities: [`docs/design/hide-and-keep.md`](../design/hide-and-keep.md)). On the Files page,
   take the item down from its Admin tab. If you cannot find it, write back at once saying so and
   asking for the address of the item.
2. **Ban the account** that posted it (Server Settings > Members).
3. **Do not open, copy or forward the material yourself.** Hide and keep seals a copy without anyone
   viewing it; the owner can only export it into a file for the authorities.
4. **Within three days, report to the Department of Justice** what you removed (RA 11930, Section
   9(a)(4): "the internet address or websites blocked, removed or taken down, or any form of
   unusual data activity using its server or facility"). The owner's export of the held copy is the
   file to hand over if they ask for it.
5. Section 7 of RA 11930 protects the person who does this: anyone who removes such material or
   reports it "shall not be held civilly, criminally or administratively liable".

The server's rules carry the line RA 11930, Section 9(a)(1), asks for (rule 8 on the rules page:
no sharing, streaming or live-streaming of child sexual abuse or exploitation material), and the
rules page gives your contact address for notices.

## Any other removal notice

A notice that something on the server is unlawful (defamation, a copyright claim, a threat): read
it, decide against the server's rules and the law, and answer the sender. Copyright claims have
their own route on the rules page (the Files page's "Report a copyright problem" and the public
takedown log). There is no fixed 24-hour clock for these in the findings; answer within days, not
weeks, and keep a note of what you decided and why.

## A preservation order (keep data, do not hand it over)

Republic Act 10175, Section 13, lets law enforcement order a service provider to preserve data:
"traffic data and subscriber information" for six months, and "content data" for six months from
the order, extendible once by six months.

1. Keep the order confidential (above).
2. Find what it names. For a held copy, set a **legal hold** on it (the owner, on Held copies), so
   it is not deleted when its year ends. For other data, copy what it names out of the server (a
   copy of `relay.db` taken safely, never by pointing `sqlite3` at the live file; the logs) into a
   sealed, dated folder only you can read.
3. **When the period ends, destroy the preserved copy** (Section 17: "shall immediately and
   completely destroy the computer data subject of a preservation"). Write down that you did.

**Not settled: the six-month standing duty.** The body of the Supreme Court's Disini decision reads
Section 13 as a duty to keep traffic data and subscriber information for six months even with no
order; its ruling line speaks of law enforcement requiring it. RA 11930, Section 9(a)(2), also
speaks of preserving "subscriber's or registration information and traffic data" for six months.
Whether either reaches a free volunteer server, and what "subscriber information" means for a server
with no sign-up, are questions for a Philippine lawyer. **Until a lawyer answers, the server keeps
what it keeps today** (web logs about 3 days, no internet addresses in its database), and its
privacy page says this question is open. Lengthening logs on a guess would cost every villager
privacy for a duty that may not exist.

## A disclosure order (hand data over)

Republic Act 10175, Section 14: law enforcement, "upon securing a court warrant", may order a
provider to "disclose or submit subscriber's information, traffic data or relevant data in his/its
possession or control within seventy-two (72) hours from receipt of the order".

1. **Check there is a court warrant.** Without one, do not hand anything over (an exception the
   findings name: a subpoena under RA 11930, Section 9(a)(5), in child exploitation cases; ask a
   lawyer what else counts).
2. You have **72 hours**. Hand over exactly what the order names, from the "holds, readable" column
   above, and nothing more.
3. For anything sealed, say so in writing: the server holds it only as ciphertext and has no key.
   RA 10175, Section 15, can require someone who knows the system "to provide, as is reasonable,
   the necessary information": explaining how the sealing works is that; the findings found no law
   that requires breaking it, or that bans end-to-end encryption.
4. Keep a copy of the order and a list of what you handed over.

## Questions still open (for a lawyer)

1. Is a free, volunteer-run HumanityOS server an "internet intermediary" (RA 11930) or a "service
   provider" (RA 10175)? Does it change for a server in Singapore run from abroad?
2. Must it keep traffic data and subscriber information for six months with no order?
3. For a server with no sign-up, is a public key, a chosen name or an internet address seen at
   connection "subscriber's information"?
4. Can an end-to-end sealed service meet RA 11930, Section 9(a)(6) ("mechanisms or measures
   designed to prevent, detect, respond or report violations"), with measures on its public rooms,
   reports and removal on notice?
5. Singapore: what other laws (online safety, takedown) reach a server rented there? The findings did
   not cover them.

Not legal advice. When a lawyer answers, put the answer in a dated finding and change this page.
