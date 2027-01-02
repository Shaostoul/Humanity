# May the Donate page quote MIT's living wage figures?

**Research date: 2027-01-01.** Not written by a lawyer, and not legal advice.

## The question

May the Donate page show what one adult needs to live in Washington State, from MIT's Living Wage Calculator, and keep
those figures in a data file of ours?

## The short answer

**Yes, for a few places, with their citation line beside the figures.** The Calculator's own questions page lets anybody
use "10 or fewer locations worth of data" straight from the website when it is cited. We use one: Washington State, the
column for one adult with no children. Their citation line for that page stands under the figures on the card, word for
word, with the day we read them, and a button opens the page itself.

**Not allowed without a licence from the Living Wage Institute:** taking more than ten places, or copying the site's data
in bulk. So the page never grows into a table of living wages for many places from this source.

## What we use

From https://livingwage.mit.edu/states/53, the column "1 ADULT, 0 children", by the year: housing $19,057, transportation
$9,108, other $4,992, food $4,786, civic $3,876, medical $3,054, internet and mobile $2,005, and annual taxes $8,437. The
page's own total before taxes is $55,316; its rounded lines add up to $55,315. They are in `data/donate/steps.json`, with
February 2026 as the month they are from.

**The whole state, never a smaller place.** That is a rule for this page, asked for on 2027-01-01: a figure for a county or
a town would hint at where a person lives.

## Findings

### 1. Ten places or fewer, from the website, cited

https://livingwage.mit.edu/pages/faqs, which says "FAQs updated February 15, 2026":

> If you plan on using 10 or fewer locations worth of data, you may use it directly off the web, taking care to cite it as:
> Living wage data sourced from the Living Wage Institute via https://livingwage.mit.edu .

### 2. More than ten needs a licence

The same page:

> If you want to use data for more than 10 locations at once, please do not scrape, extract, or export the data available on
> the site . Instead, please submit a request to license the data via the contact form , and a member of the Living Wage
> Institute team will follow up with you.

### 3. How one page is cited

The same page, under "How should I cite a page from the Living Wage Calculator?":

> Each page should be cited as Living wage data sourced from the Living Wage Institute via
> https://livingwage.mit.edu/[Insert Geography]/[Insert Code]. Accessed on [Insert Date Accessed].

Our line: "Living wage data sourced from the Living Wage Institute via https://livingwage.mit.edu/states/53. Accessed on
January 1, 2027."

### 4. The Institute's own page says "counties"

https://www.livingwage.institute/contact-lwc, no date on it, read 2027-01-01:

> Please note: You are welcome to use up to 10 counties of data for free, directly on the Living Wage Calculator's site.
> There is a fee for tabular data extracts and other data products offered by the Living Wage Institute .

### 5. How old the figures are

https://livingwage.mit.edu/states/53: "The data on this page was last updated on February 15, 2026."

## Still unknown

- **Whether a state counts as one location.** One page says "locations", the other "counties", and neither speaks of a
  state's own page, which has its own citation form (`/states/53`). We read it as one location. A message through the
  Institute's contact form would settle it, and costs nothing.
- **Whether a copy in a data file is still "directly off the web".** We copy eight numbers by hand from one column, and say
  whose they are. The sentence about extracting names more than ten locations. The same message would settle it.

## Sources not reached

https://livingwage.mit.edu/pages/about, /pages/usage and /articles answered 404 on 2027-01-01; a page of terms was looked
for there and not found. The technical documentation (a PDF linked from the methodology page) was not read.

## What this means for the project

**Certain**
- The citation line must stand wherever the figures stand. `cite` in `data/donate/steps.json` holds it, and it is never
  translated.
- When somebody reads the figures again, the day in the citation, the month of each line (`as_of`) and the amounts change
  together. The Calculator is updated about once a year.

**Judgement calls**
- The card says the figures are MIT's estimate, that MIT is a university, and that they are not what Shaostoul spends today.
  The Calculator's makers say it covers basic needs only, so nobody should read the amount as a salary.
- Each server's owner can change the step. An owner who takes figures from somewhere else says so in the same place.

Not written by a lawyer, and not legal advice.
