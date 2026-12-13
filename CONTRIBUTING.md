# Contributing to HumanityOS

Thank you for your interest. This page is a map: the steps themselves live in
[docs/contributor/](docs/contributor/README.md), in the order a newcomer needs them.
(Rewritten 2026-12-11 as a pointer, after its own copy of the folder tree went stale in the
2026-11-01 crate split.)

## The path, in order

1. **Set up your computer:** [setup-windows.md](docs/contributor/setup-windows.md) or
   [setup-linux.md](docs/contributor/setup-linux.md) (with a note on macOS). The tools, the code and
   the one-time setup.
2. **Build it and run it:** [first-build-and-run.md](docs/contributor/first-build-and-run.md). The
   first build, starting the app without touching your own profile, reading its log, and a local
   server and website.
3. **The daily loop:** [dev-loop.md](docs/contributor/dev-loop.md). Which check to run for which
   change, and how long each takes.
4. **What guards the code:** [checks-and-lints.md](docs/contributor/checks-and-lints.md). What each
   check looks at, and how to read a failure.
5. **Words and docs:** [words-and-docs.md](docs/contributor/words-and-docs.md). Every word a person
   reads comes from one file, by key; the rules for documents.
6. **Your first pull request:** [first-pull-request.md](docs/contributor/first-pull-request.md).
   From a change to a merged contribution.

## No GitHub account?

Give it from inside the app: the **Donate** page, **Give something you made**. Choose a file or a
folder (the app packs a folder for you), say what it is and what name to show, and tick one box to agree
to the licence below; it goes encrypted to the person who looks after HumanityOS. Details:
[first-pull-request.md](docs/contributor/first-pull-request.md#no-github-account-give-it-from-the-app)
and [docs/design/contributions.md](docs/design/contributions.md).

## Going further

- **How it is put together:** [02-ARCHITECTURE.md](docs/contributor/02-ARCHITECTURE.md), the one-page
  map of the workspace and its crates. Where each file lives: [code-map.md](docs/ai/code-map.md); one
  page per crate: [docs/crates/](docs/crates/README.md).
- **Adding things** (pages, data, shaders, models, sounds, planets): the walkthroughs in
  [docs/dev/](docs/dev/README.md).
- **Modding** (changing the game with a text editor, no code):
  [modding-basics.md](docs/user/creating/modding-basics.md), and the guides beside it in
  [docs/user/creating/](docs/user/creating/README.md).
- **Every other document,** by audience: [docs/README.md](docs/README.md).

## Finding something to do

Ask in the chat ([united-humanity.us/chat](https://united-humanity.us/chat)) or look at the
[GitHub issues](https://github.com/Shaostoul/Humanity/issues). Before building anything, search
[docs/FEATURES.md](docs/FEATURES.md) and [docs/BUGS.md](docs/BUGS.md): if it exists, improve it; if
the bug is fixed, do not fix it again. For a large change, open an issue or ask in the chat first.
Small pull requests are easier to review than large ones.

## The licence of what you contribute

A contribution is accepted under the licence of the folder it lands in ([LICENSING.md](LICENSING.md)):
code under the GNU AGPL 3.0 or later, Library and documentation text under CC BY-SA 4.0, data under
CC0 1.0. Opening a pull request means you agree to that; offering work from the app, you agree by
ticking "I agree" beside the same terms. You keep the copyright in what you wrote:
there is no copyright assignment and no contributor licence agreement. Bring in someone else's work
only when its licence allows it, with its licence file beside it and a line in `LICENSES.md` or
`data/credits.ron`. Never paste text from a source the registry marks `use: facts`
(`data/sources/registry.json`); restate the fact in your own words and cite the source. A fork is
welcome under its own name: [docs/legal/trademark-policy.md](docs/legal/trademark-policy.md).

## How we treat each other

The [code of conduct](CODE_OF_CONDUCT.md) covers the repository, the project's Discord and its
server, and applies the rules the server already publishes.

The project values long-term integrity: clarity beats cleverness, explicit beats implicit, stability
beats speed, and a feature that works simply and predictably is better than one that is
sophisticated and fragile.
