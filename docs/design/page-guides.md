# Every page's guide, on the page

> Code: `src/gui/widgets/page_guide.rs` (app), `web/shared/page-guide.js` and `page-guide.css` (website).
> Data: `data/help/topics.json` (the words, which topics each page has),
> `data/help/page_guides.json` (sizes, and the pages whose guide starts folded).
> Companions: [ui-system.md](ui-system.md) (hints), [navigation-redesign.md](navigation-redesign.md)
> (the corners), [../PAGES.md](../PAGES.md) (which pages are one column).

## 1. What was asked

The operator, 2026-12-24, after a list of every page:

> "Does everything have their guide/tutorial built into them? I imagine most should be always visible
> since we have so much screen real estate."

What was true that day: all 43 pages of the app and 44 of the website's 53 had a guide written in
`data/help/topics.json`, and none of them showed it. It opened from the ? button or the Menu's Help.

## 2. The rule

A page's guide is on the page. One shared part draws it, so no page places or words its own.

| The page | Room | Where the guide stands |
|---|---|---|
| One column | the empty strip right of the column holds it | in that strip; the column stays in the middle |
| Things side by side | the page keeps at least `least_page` beside it | a strip down the page's right side |
| Either | not enough | folded to its tab, which opens it over the page |

- **Open or folded is the person's choice, kept for each page.** Until they choose, it is open, except
  on the pages `start_folded` names: those whose own things need the whole width (Chat, Maps, Roadmap,
  Studio, Watch).
- **A folded guide leaves a slim tab, Guide, at the page's right edge**, level with the top of the guide, its word
  reading up along the edge. The tab opens the guide and the guide's own Fold button folds it. The operator chose
  it on 2026-12-24 over a button in the top bar: "Page's edge". The top bar stays as it is.
- **The tab never covers words.** The page gives it a strip of its own (`tab` in `page_guides.json`, 24 points),
  left of which the page and its scroll bar end. A one-column page gives as much on its left, so its column
  stays in the middle. A page with a guide opened over it keeps the strip, so nothing moves when it folds.
- **A guide opened over a page is for that visit.** It is folded again when the person comes back.
- **It never moves a one-column page's column** (the operator's centring of 2026-12-23).
- **It scrolls by itself** when it is longer than the window, and the page under it does not move.
- **A phone has no strip and no tab.** Its guide stays in the Menu's Help.
- **The world and the title screen have none**: the screen is the game's there.
- The ? button and the Menu's Help stay, with the same words and the keys.

## 3. The words

Checked 2026-12-24, every page against what its guide says:

- **The nine website pages with no guide need none.** Join, Page not found, Privacy, the Wallet guide, Add
  someone, Hi, Money, the read-only chat and the technical introduction are each an explanation already. They
  have no tab.
- **The usual guide is about 140 words.** Two are far longer: Settings (1,344) and Chat (1,249, which starts
  folded). They scroll by themselves, so nothing was cut from them.
- **"How this page works" on Apps, Files and How-to stays.** It says why the page is as it is, with the
  research behind each reason; the guide says how to use the page.

Play's pages are the Play pages session's; a new page there shows its guide by having a topic.
