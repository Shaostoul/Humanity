# Live funding: figures read from Patreon and GitHub Sponsors by themselves

**Status (checked against the code 2026-12-22):** not built. The figures an owner typed in by hand
(2026-11-22) were this document's first rung. They became a server's **books** on 2026-12-22, with regular
costs and income, a dated history and one address, `/money`: [money-page.md](money-page.md), which is where
the shape, the limits, the editor and the page are now described. What is left here is the part that would
read a figure without anyone typing it.

> The operator, 2026-11-22: "Can we update the values live?"

## What it would do

- **GitHub Sponsors.** Believed to be readable through GitHub's GraphQL API with a token the owner
  creates (the exact fields and scopes are to be confirmed from GitHub's own documentation in the
  dated finding below, not taken from memory).
- **Patreon.** Believed to be readable through Patreon's API with a creator access token (again
  confirmed from Patreon's documentation first).
- **CashApp.** No public API: stays typed by hand.

**It offers, and the owner publishes.** The books are signed by the owner's own key, and a server never holds
that key, so a server cannot write a line in them. What was read would wait in the owner's editor the way a
line that falls due does ("Received", with the amount filled in), for them to keep or change. That also keeps
the rule that history is only what the owner wrote down.

**Secrets.** The tokens are the owner's to add and stay on the server (`data/` files outside git,
like `data/backup.key`), never in `server-config.json`, never in an API response, never read or
printed by an agent.

**Before building it:** read each platform's current terms and API documentation from its own
pages and write a dated finding (`docs/reference/findings/`), since a platform's rules decide
what may be fetched and displayed; and compare open alternatives for the reader. Not done now.
