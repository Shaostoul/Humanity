# Real products: real makers' goods in the Market

Code: `src/gui/pages/real_products.rs`, `web/pages/real-products.js`. Data: `data/products/`. Pictures:
`scripts/gen-pc-pictures.js`. Status: **rungs 1 and 2 built 2027-01-01**; the rest is the plan.

The operator, 2027-01-01: "Can we add the manufacturers and their stock to our game? Like, Corsair has all of this stuff. Let's
add it to the game so people can see it in-game and buy it as a real product?" What we may do without asking anybody, what
needs the maker's yes and what we never do: [the finding of the same day](../reference/findings/2027-01-01-real-makers-products-in-the-app.md).

## What it is

A shelf in the Market, beside the Directory and the Classifieds: real things from real makers, each with a picture, its size
and weight, what fits, and a button to its maker's own page. It is a shelf to look at, not a shop:

- **Nothing is bought inside HumanityOS, and no link pays us.** Each card says that it is a real product, and the shelf says
  that the makers have nothing to do with HumanityOS.
- **Makers from A to Z, no paid place, the same facts for everyone.** A maker who asks to be taken down is taken down.
- **Facts are written down by us**, one by one, each file with the page and the day they were read. Never a copied catalog,
  never a shop page read by a program where its terms forbid it. So there is no price on the shelf: the button says where it is.
- **A picture is our own drawing** of a plain shape in true proportions, or somebody's whose license allows it, with that
  license beside it. Never a maker's photo or logo without its yes, and never a model of somebody's product as a file to print.
- **Never "safe".** Where no recall was found, the words are: "No recall found in the US agency's list on [day]. Check the
  maker's page."

## The data

`data/products/makers.json` lists the makers, from A to Z. Each has a file, `data/products/<maker>.json`, with its products:

| Field | What it is |
| --- | --- |
| `id`, `name`, `line` | The product, and one plain sentence of ours |
| `category` | One of `data/market/categories.json`, so the Market's groups work here too |
| `picture` | A drawing of `data/gui/pictures/`, `by` and `license` beside it |
| `mm`, `grams` | Depth, width and height; weight, left out where nobody has read it |
| `facts` | More of them: a name, and a text (`is`) or a length (`mm`), which both apps show in centimeters |
| `models` | The numbers on the box or the label. Recalls are matched by them |
| `link`, `read` | The maker's own page, and the day it was read |

**One source:** what else speaks of a product names it, `<maker>/<id>`, and repeats nothing. The dream PC's cases do
(`data/donate/parts/dream-pc.json`). A new maker is a new file and a line in the list; no code.

Files with a license of their own (a maker's 3D model) lie in `data/products/licensed/<maker>/` with the license beside
them, because everything else here is public domain.

## The rungs

1. **The shelf (built 2027-01-01).** Six makers, in both apps: Framework's laptop and the five cases of the dream PC.
2. **Recalls, and "I own one" (built 2027-01-01).** A thing in Stuff has a model number, and the shelf's button puts a product there with it.
   The server takes the whole list of the US Consumer Product Safety Commission (10,152 recalls on 2027-01-01, 28 MB) when
   somebody first asks that day, and hands on each one's day, title, page and the numbers in its text: 612 KB packed
   (`GET /api/recalls`, src/relay/recalls.rs). No timer runs, and nothing is kept on disk. A device takes all of it once a
   thing has a number, holds it for that run only, and compares at home, so **nobody learns what a person owns**, the server included.
   - **Which numbers** (crates/humanity-protocol/src/recalls.rs): the agency's own field for the model is empty in every recall, so
     they come out of its sentences, its products' names, its captions and its barcodes: 4 to 24 letters and digits with a digit
     among them, dashes and spaces aside. One that stands in more than five recalls is a year or a size, and is left out.
     2,324 of the recalls name none, and no number can find those.
   - **A name alone never counts:** the word "Corsair" stands in two old recalls, of a ceiling fan and of a toy airplane.
   - **What is said** (src/gui/pages/stuff_recalls.rs, web/shared/recalls.js): "A recall names this number. Compare it with yours:
     another product can have the same one.", the agency's title, its day and its page, and that the titles are the agency's. The
     thing is marked in the list, and a line above the list counts such things.
   - **Not yet:** other countries' lists (the EU's is called Safety Gate; its terms were not read), and a warning on what members offer
     each other in the Market, where selling a recalled product is against US law.
3. **True size, in 3D.** The product's plain shape in the spec sheet's window (docs/design/spec-sheets.md), beside a person. Framework
   publishes the outer model of its laptop under CC BY 4.0: that one is shown as it is, with their name and the license.
4. **Add what you own.** A form in the Market: maker, name, model number, size, your own photo. It stays on the device, and a
   button offers it to HumanityOS the way other gifts are offered (the Donate page), where it becomes a file like the others.
5. **The mall** (the operator's wish, after the MMO is properly playable): the same shelf as a place to walk through, at true size.

## Budgets

A shelf reads its files once, a few kilobytes each. The recalls are 612 KB, once for a run of
the app or a visit to the page, and only where a thing has a number. Looking one up is one step in a table.
