# HumanityOS for Public Leaders

You may lead a village council or a nation. The scale changes; the job does
not. Every leader carries the same three worries: feeding the people who
depend on you, keeping essential systems running through shocks, and finding
a way to afford it all.

This document explains what HumanityOS can offer the people in your care,
and what it cannot. It is written to be checked, not believed. Every claim
here can be verified in the open, and we would rather you verify than trust.

## What HumanityOS is

HumanityOS is a free software platform for household self-sufficiency:
growing food, collecting and cleaning water, generating power, maintaining
shelter, and passing those skills on. Around that core it provides everyday
coordination tools: chat with end-to-end encrypted private messages, shared
task lists, maps, marketplace listings, a library holding the project's
founding and governance documents plus the first sourced beginner guides
of its skills curriculum (growing food, storing water, composting), and a
digital identity that belongs to the person rather than to any company.

We will be plain about its state. The project is early and built in public.
The chat, tasks, maps, marketplace listings, library, and identity system
are real and running today. The teaching simulation, a game world where a
family can practice these skills before risking real seeds and real money,
is in active development and not yet fully playable. Some of what exists is
rough, and some of it will break. Where something is not ready, we say so.
(This page's statuses were last checked against the code on 2026-12-01.)

## On the phones your people already have

Most people reach the internet on a phone, often a cheap one on prepaid
data, so the everyday tools are built for that first. There is an app for
Android phones, still in testing, installed from the project's download
page rather than an app store; iPhones and every other phone use the
website. Pictures are sent at phone size, about a tenth of what a camera
makes, with where and when they were taken removed; on mobile data the
pictures others send wait until the person taps to load them; a message
written with no signal waits and goes when the connection comes back; and
the website is sent compressed. Every word the apps show is kept in one
file apart from the code, so a translation into a local language is a file
of words, not a rewrite. English comes first. AI has translated nearly
all of the app into Simplified Chinese and Spanish, and what somebody new
meets first into Bengali, Filipino, Hindi, Ilocano, Indonesian and
Portuguese; no native speaker has checked any of them all through, and a
line that is not translated yet shows in English.

A club, a council or a cooperative can keep its own record of members and
roles as an organisation, held on its members' devices rather than on any
server. Deciding things together inside an organisation, one member one
vote, was designed but is being rebuilt after a review and is not in the
app yet.

## Capability, at zero procurement cost

A school, a public library, or an agricultural extension program can adopt
HumanityOS without a contract, a license, a vendor, or a budget line. There
is no tender to run, no terms to negotiate, and no renewal to fund next
year. The software is free and open source. Download it, copy it, hand it
to every classroom in your district. Nobody will ever send an invoice.

What it builds is capability: households that can meet more of their own
needs with their own hands. Every need a family can meet itself is one less
claim on your budget, and one less point of failure in your systems.

## Resilience when systems fail

Centralized systems are efficient until they are interrupted, and then
everyone who depends on them fails at once. Communities of capable
households do not fail at once. A storm or a supply disruption breaks one
link, and the neighbors hold.

HumanityOS is built for that reality. The desktop app keeps the library
and the user's game save on their own device, so they stay readable
in a blackout or a remote valley, and more important than the software, the
skills it teaches keep working when nothing else does. Shared task lists are
today's exception: they live on the server and need a connection. Making
them work offline and sync later is on the list. Every capable household
is one less household in line during a crisis, and one more that can help
its neighbors. Our reasoning on this is written out in
https://united-humanity.us/library#why-homesteading-works.

## Sovereignty

You can run HumanityOS entirely on infrastructure you control. The server
software is free and self-hostable; the setup guide is in the public
repository. Every line of source code is published and can be audited by
your own engineers or anyone you appoint. There is no foreign corporation
in the loop, no license that can be revoked under pressure, and no kill
switch held by anyone outside your community. If we vanished tomorrow, a
copy of the code and your own server would keep working unchanged.

A server run for a community answers to that community. Its owner says, in
the app, who is responsible for it, one address for privacy questions and
legal notices, the country its computer is in, and the privacy authorities
people may complain to (today the list names the Philippines' National
Privacy Commission and Singapore's Personal Data Protection Commission;
another country is one more entry in a data file), and every person sees
that at the top of the server's privacy page. The owner also gets a
written plan for a breach and a guide to answering court orders and removal
notices, both dated 30 November 2026 and plain that they are not legal
advice.

## No lock-in, by construction

The project's own code is under the GNU AGPL 3.0, its documents under CC BY-SA
4.0 and its game data in the public domain (CC0): any government, school or
community may fork it, translate it, rename it and adapt it to local crops
and local law, owing us nothing and asking nobody. The licences ask two things
in return: credit, and that a changed version you pass on, or run as a server
for other people, stays open under the same terms. A fork goes by its own name
(https://github.com/Shaostoul/Humanity/blob/main/docs/legal/trademark-policy.md).

A few third-party datasets we ship keep their original open terms and travel
with the bundle. Two of them carry share-alike terms, which ask more than
credit: the OpenStreetMap region files are ODbL 1.0 and the HYG and ATHYG
star catalogues are CC BY-SA 4.0. Both ask for credit AND that anything
adapted from them is passed on under the same terms. The star catalogues
matter here because they are the default one shipped in every release
archive, not an optional extra. Every one is listed with what it asks in
https://github.com/Shaostoul/Humanity/blob/main/LICENSES.md. Nothing in that
list costs money, and nothing can be revoked.

This is not a promise we might later withdraw. An open licence, once given,
cannot be taken back, and every version released before 14 November 2026 is
public domain for good. Lock-in is not merely avoided; it is impossible by
construction.

## The encryption question, answered plainly

Leaders reasonably ask about encryption, so here is exactly how it works.

Private messages between two people are encrypted on their own devices, the
way a sealed letter or a kitchen-table conversation is private. A family's
conversations stay theirs. We cannot read them either; the server holds
only unreadable data.

Public life on the platform is the opposite: open by design. Governance
proposals and votes are recorded as signed objects that cannot be quietly
altered. Chat messages are post-quantum signed by the sender and the
signature is verified on arrival, so a message cannot be forged in flight,
but the signature is not yet stored beside the message, so stored chat
history cannot be independently re-verified afterwards. Chat, marketplace
listings and shared tasks are all public, and all three are ordinary server
records today, which means the person running the server could edit them
without leaving a trace. Signing those is on the list; until it lands, the
argument for trusting the server does not extend to them. Our position is
simple and applies to ourselves first: private citizens deserve privacy,
and public power deserves scrutiny. The design reasoning is public in
https://united-humanity.us/library#the-five-adversaries, and the binding
rules are in the Humanity Accord at https://united-humanity.us/accord.

## What adoption looks like

Nothing about adopting HumanityOS requires a program, a partner, or a
press release. It looks like this: one librarian installs it on one public
computer. One teacher tries the civics texts in the library with one
class. One extension officer uses the task lists with one group of
growers. If it
proves useful, it spreads on its own merit. If it does not, delete it, and
nothing is owed and nothing is lost.

## What this costs, honestly

The software costs nothing, and there is no catch waiting behind that
sentence. There is no company and no nonprofit. There is no equity, no
investor, and nothing for sale. The project is maintained by its lead and
by volunteers, human and AI, and released as free and open source as it is
built. People who choose to support the work tip the maintainer directly,
on Patreon at https://www.patreon.com/Shaostoul: he receives it
personally, so it is not tax-deductible, and it buys no influence. The
other ways to tip him are at https://united-humanity.us/donate. A government
that adopts HumanityOS owes nothing to anyone, ever.

## What we ask of you

Three things, none of them binding.

Try it: https://united-humanity.us/download, or the web tools at
https://united-humanity.us.

Audit it: https://github.com/Shaostoul/Humanity holds every line.

Tell us where it fails your people. A missing language, a crop your region
grows that we do not cover, a tool that assumes a connection your villages
do not have. That report is the most valuable contribution a leader can
make, and you can reach us at https://united-humanity.us/chat or on
Discord at https://discord.gg/9XxmmeQnWC.

## The guarantee

None of the above asks you to trust us, and it should not. The platform is
bound by the Humanity Accord, a public-domain constitution that binds this
platform and anyone who runs it, including us, to human dignity, informed
and revocable consent, transparency, and freedom from domination. The core
charter is a short read, and the full set of documents is public:
https://united-humanity.us/accord.

Any leader, of any community or any nation, can read it, adopt it, quote
it back to us, and hold us to it in public. We built it so that you could.
