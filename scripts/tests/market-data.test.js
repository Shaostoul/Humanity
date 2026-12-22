// Earth's real market data (docs/design/colonies.md section 3.2): the readers in
// scripts/lib/market-read.js pick the right number out of each source's own published text, and refuse
// rather than guess; and the file the apps read, data/market/earth.json, is whole.
// The fixtures are excerpts of the sources as they were read (scripts/tests/fixtures/market/).
//
// Run: node --test scripts/tests/market-data.test.js   (CI runs every scripts/tests/*.test.js)

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const vm = require("node:vm");

const R = require("../lib/market-read.js");
const M = require("../market-data.js");

const ROOT = path.resolve(__dirname, "..", "..");
const json = (rel) => JSON.parse(fs.readFileSync(path.join(ROOT, rel), "utf8"));
const fixture = (name) => fs.readFileSync(path.join(__dirname, "fixtures", "market", name), "utf8");
const TODAY = "2026-12-21";

test("numbers are read as the sources print them, and anything else is no number", () => {
  assert.strictEqual(R.number("1,900"), 1900);
  assert.strictEqual(R.number("20.6"), 20.6);
  assert.strictEqual(R.number("0.1"), 0.1);
  assert.strictEqual(R.number(".5"), 0.5);
  // "8222,000" is a footnote's 8 glued to 222,000: its commas are in the wrong places.
  for (const t of ["W", "NA", "--", "", "e", "1,9x", "8222,000", ">140,000", "1,2,3"]) assert.strictEqual(R.number(t), null, t);
  assert.deepStrictEqual(R.year("2025e"), { year: 2025, estimate: true });
  assert.deepStrictEqual(R.year("2024"), { year: 2024, estimate: false });
  assert.strictEqual(R.year("1,280"), null);
});

test("units: each price and amount against a sum anyone can do", () => {
  const near = (a, b) => assert.ok(Math.abs(a - b) < 1e-6 * Math.abs(b), `${a} is not ${b}`);
  // A dollar a pound is 2.20462 dollars a kilogram (1 / 0.45359237), 100 cents likewise.
  near(R.dollars(1, "usd_lb", "kg"), 2.2046226218);
  near(R.dollars(100, "cents_lb", "kg"), 2.2046226218);
  near(R.dollars(1000, "usd_t", "kg"), 1);
  near(R.dollars(31.1034768, "usd_ozt", "g"), 1);
  near(R.dollars(3.785411784, "usd_gal", "l"), 1);
  near(R.dollars(5.6, "usd_corn_bushel", "kg"), 0.1 * 2.2046226218);
  near(R.dollars(1, "usd_thousand_ft3", "m3"), 1 / 28.316846592);
  // Amounts: a year's daily average times its days, 366 in a leap year.
  near(R.amount(1, "thousand_bbl_a_day", "bbl", 2025), 365000);
  near(R.amount(1, "thousand_bbl_a_day", "bbl", 2024), 366000);
  near(R.amount(2, "million_t", "t", 2025), 2e6);
  near(R.amount(1, "thousand_bags_60kg", "t", 2025), 60);
  near(R.amount(2204.6226218, "million_lb", "t", 2025), 1e6);
  assert.throws(() => R.convert(1, "lb", "l"), /cannot become/);
  assert.throws(() => R.convert(1, "stone", "kg"), /no measure called "stone"/);
  assert.throws(() => R.dollars(1, "lb", "kg"), /not a price unit/);
});

test("a year still running is not read: the sources print projections for it", () => {
  assert.ok(R.finished(2025, 12, TODAY));
  assert.ok(!R.finished(2026, 12, TODAY));
  // A crop year runs into the next September.
  assert.ok(R.finished(2025, 21, TODAY));
  assert.ok(!R.finished(2025, 21, "2026-03-01"));
});

// USGS Mineral Commodity Summaries 2026, as pdftotext -raw gave the chapters on 2026-12-21.
test("USGS: the world's raw steel and the US's, by table, row and column", () => {
  const text = fixture("usgs-mcs2026-iron-steel.txt");
  const world = R.usgs(text, { data_in: "million metric tons", table: "World Production", row: "World total (rounded)", column: 4 });
  assert.deepStrictEqual([world.value, world.year, world.estimate], [1900, 2025, true]);
  const pig = R.usgs(text, { data_in: "million metric tons", table: "World Production", row: "World total (rounded)", column: 2 });
  assert.deepStrictEqual([pig.value, pig.year], [1300, 2025], "column 2 is pig iron's 2025");
  const us = R.usgs(text, { data_in: "million metric tons", table: "Salient Statistics", row: "Raw steel production", column: "last" });
  assert.deepStrictEqual([us.value, us.year], [82, 2025]);
  const earlier = R.usgs(text, { table: "Salient Statistics", row: "Raw steel production", column: 1 });
  assert.deepStrictEqual([earlier.value, earlier.year, earlier.estimate], [85.8, 2021, false]);
});

test("USGS: a price whose label takes two lines, and a footnote's mark glued to a number", () => {
  const text = fixture("usgs-mcs2026-lithium.txt");
  const price = R.usgs(text, { table: "Salient Statistics", under: "Price, annual average-real", row: "dollars per metric ton", column: "last" });
  assert.deepStrictEqual([price.value, price.year, price.estimate], [9000, 2025, true]);
  const world = { table: "World Mine Production", row: "World total (rounded)", column: 2 };
  assert.throws(() => R.usgs(text, world), /no number in column 2/, "8290,000 is not read as eight million");
  const got = R.usgs(text, { ...world, footnote: "8" });
  assert.deepStrictEqual([got.value, got.year, got.estimate], [290000, 2025, true], "the e is on the heading, Mine productione");
  assert.throws(() => R.usgs(text, { ...world, footnote: "7" }), /no longer has footnote 7/);
  // A glued mark that still groups in threes: nine times too big, so it is refused beside its neighbour.
  assert.throws(() => R.usgs(text.replace("8290,000", "829,000"), { ...world, footnote: "8" }), /jumps from 222000 to 29000/);
});

test("USGS: a changed unit, a missing row or table, or a column outside the table is refused", () => {
  const text = fixture("usgs-mcs2026-iron-steel.txt");
  const ok = { data_in: "million metric tons", table: "World Production", row: "World total (rounded)", column: 4 };
  assert.throws(() => R.usgs(text, { ...ok, data_in: "thousand metric tons" }), /its unit changed/);
  assert.throws(() => R.usgs(text, { ...ok, table: "World Mine Production" }), /no table headed/);
  assert.throws(() => R.usgs(text, { ...ok, row: "Moon total" }), /no row/);
  assert.throws(() => R.usgs(text, { ...ok, under: "Mars" }), /no line "Mars"/);
  assert.throws(() => R.usgs(text, { ...ok, column: 5 }), /outside the table/);
  assert.throws(() => R.usgs("nothing", ok), /Mineral Commodity Summaries chapter/);
});

// USDA's shop prices as published on 2026-12-10: October 2025 has no number.
test("a CSV: quoted cells, a year's average with a month missing, and a projection left alone", () => {
  assert.deepStrictEqual(R.cells('a,"b, c","say ""hi""",'), ["a", "b, c", 'say "hi"', ""]);
  // The published file starts with a byte-order mark, which the fixture leaves out.
  const text = "\uFEFF" + fixture("usda-ers-retail-milk.csv");
  const milk = { where: { Data_Item: "Milk, fresh, whole, fortified-gallon retail price", Units: "Dollars per gallon" }, year: "Year", value: "Value", many: "months" };
  const got = R.csv(text, milk, TODAY);
  assert.strictEqual(got.year, 2025, "2026 is not finished");
  assert.strictEqual(got.months, 11);
  // (4.025+4.026+4.05+4.074+4.022+4.029+4.162+4.171+4.129+3.997+4.047) / 11
  assert.ok(Math.abs(got.value - 44.732 / 11) < 1e-9, String(got.value));
  assert.throws(() => R.csv(text, { ...milk, many: undefined }, TODAY), /11 rows .* not one/);
  assert.throws(() => R.csv(text, { ...milk, where: { ...milk.where, Units: "Dollars per litre" } }, TODAY), /no finished year/);
  assert.throws(() => R.csv(text, { ...milk, value: "Price" }, TODAY), /no column "Price"/);
  const short = text.split("\n").filter((l) => !/^2025,May/.test(l)).join("\n");
  assert.throws(() => R.csv(short, milk, TODAY), /2025 has 10 months/);
});

test("a CSV: countries added up, and one row for one country", () => {
  const text = [
    "Commodity_Code,Country_Code,Market_Year,Attribute_Description,Unit_Description,Value",
    '0410000,US,2025,"Production","(1000 MT)",54136.0000',
    '0410000,E4,2025,"Production","(1000 MT)",100.0000',
    '0410000,US,2025,"Exports","(1000 MT)",9.0000',
    '0410000,US,2024,"Production","(1000 MT)",1.0000',
    '0440000,US,2025,"Production","(1000 MT)",7.0000',
    '0410000,US,2026,"Production","(1000 MT)",99.0000',
  ].join("\r\n");
  const wheat = { where: { Commodity_Code: "0410000", Attribute_Description: "Production", Unit_Description: "(1000 MT)" }, year: "Market_Year", value: "Value", finished: 21 };
  assert.deepStrictEqual(R.csv(text, { ...wheat, many: "sum" }, TODAY), { value: 54236, year: 2025 });
  assert.deepStrictEqual(R.csv(text, { ...wheat, where: { ...wheat.where, Country_Code: "US" } }, TODAY), { value: 54136, year: 2025 });
  assert.deepStrictEqual(R.csv(text, { ...wheat, many: "sum", not: { Country_Code: ["US"] } }, TODAY), { value: 100, year: 2025 });
});

test("a spreadsheet: the newest finished year, and a moved column or changed unit refused", () => {
  const file = (name, text) => ({ name, read: () => Buffer.from(text) });
  const c = (ref, v) => `<c r="${ref}" t="s"><v>${v}</v></c>`;
  const book = (strings, rows) => [
    file("xl/workbook.xml", '<workbook><sheets><sheet name="Notes" sheetId="1" r:id="rId1"/><sheet name="T &amp; F" sheetId="2" r:id="rId2"/></sheets></workbook>'),
    file("xl/_rels/workbook.xml.rels", '<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Target="worksheets/sheet2.xml"/></Relationships>'),
    file("xl/sharedStrings.xml", `<sst>${strings.map((s) => `<si><t>${s}</t></si>`).join("")}</sst>`),
    file("xl/worksheets/sheet2.xml", `<worksheet><sheetData>${rows}</sheetData></worksheet>`),
  ];
  const strings = ["All wheat", "2024/25", "2025/26", "2026/27", "farm price (dollars per bushel)", "Durum"];
  const row = (n, cls, yr, v) => `<row r="${n}">${c(`A${n}`, cls)}${c(`B${n}`, yr)}<c r="G${n}"><v>${v}</v></c></row>`;
  const rows = `<row r="2">${c("G2", 4)}</row>${row(3, 0, 1, 5.52)}${row(4, 0, 2, 5.0599999999999996)}${row(5, 5, 2, 9)}${row(6, 0, 3, 7)}`;
  const recipe = { sheet: "T & F", expect: { G2: "dollars per bushel" }, where: { A: "All wheat" }, year: "B", year_like: "^(\\d{4})/", value: "G", finished: 21 };
  assert.deepStrictEqual(R.xlsx(book(strings, rows), recipe, TODAY), { value: 5.06, year: 2025 });
  assert.throws(() => R.xlsx(book(strings, rows), { ...recipe, expect: { G2: "dollars per tonne" } }, TODAY), /the sheet changed/);
  assert.throws(() => R.xlsx(book(strings, rows), { ...recipe, sheet: "Table 9" }, TODAY), /no sheet "Table 9" \(it has Notes, T & F\)/);
  assert.throws(() => R.xlsx(book(strings, rows), { ...recipe, where: { A: "Rye" } }, TODAY), /no finished year/);
});

test("vehicles (Federal Reserve) and steel's price (Census): their own tables, read and refused", () => {
  const fed = fixture("fed-g17-table3.htm");
  assert.deepStrictEqual(R.fedAssemblies(fed, { row: "Autos" }, TODAY), { value: 1.28, year: 2025 }, "the year's average, not a quarter's");
  assert.deepStrictEqual(R.fedAssemblies(fed, { row: "Light" }, TODAY), { value: 8.7, year: 2025 });
  assert.throws(() => R.fedAssemblies(fed, { row: "Bicycles" }, TODAY), /0 rows called "Bicycles"/);
  assert.throws(() => R.fedAssemblies(fed.replace("Millions of units", "Thousands of units"), { row: "Autos" }, TODAY), /no longer says/);
  assert.throws(() => R.fedAssemblies(fed.replace("2025<br>Average", "2025<br>Q3"), { row: "Autos" }, TODAY), /not a year's average/);
  assert.throws(() => R.fedAssemblies(fed, { row: "Autos" }, "2025-12-31"), /2025 is not over/);
  const steel = fixture("census-ft900a-2025-12.txt");
  const got = R.censusSteel(steel);
  // 25,091,021 thousand dollars over 22,930,357 tonnes.
  assert.strictEqual(got.year, 2025);
  assert.ok(Math.abs(got.value - 1094.227) < 0.001, String(got.value));
  assert.throws(() => R.censusSteel(steel.replace(/2025 Final 2024 Final/, "2025 YTD 2024 YTD")), /only December's report/);
  assert.throws(() => R.censusSteel(steel.replace("metric tons/value", "short tons/value")), /no longer says/);
});

test("data/market/earth.json is whole: every number has a registered source, an address, a day and its words", () => {
  const args = [json("scripts/market-recipes.json"), json("data/sources/registry.json"), json("data/i18n/en.json")];
  const data = json("data/market/earth.json");
  assert.deepStrictEqual(M.problems(data, ...args), []);
  assert.ok(data.goods.length >= 38, `${data.goods.length} goods`);
  // And the check sees what it should: seen to fail 2026-12-21 with three sources not registered yet.
  const broken = structuredClone(data);
  broken.goods[0].price.source = "a-blog";
  broken.goods[0].price.url = "";
  broken.goods[1].price.per = "furlong";
  broken.goods.push({ id: "unobtainium", name: "earth_market.good.unobtainium", kind: "myths" });
  const said = M.problems(broken, ...args).join("\n");
  for (const want of [/"a-blog" is not in/, /no address/, /earth_market\.per\.furlong/, /unobtainium: its kind/, /unobtainium: no recipe/, /unobtainium: it has no number/]) assert.match(said, want);
});

test("the file is written so Notepad shows it plainly, and says the same when read back", () => {
  const data = json("data/market/earth.json");
  const text = M.text({ ...data, _comment: M.COMMENT });
  assert.deepStrictEqual(JSON.parse(text), { ...data, _comment: M.COMMENT });
  assert.strictEqual(fs.readFileSync(path.join(ROOT, "data/market/earth.json"), "utf8").replace(/\r\n/g, "\n"), text, "run node scripts/market-data.js: the file is not as the script writes it");
});

/** web/pages/colony-market.js as /colony loads it, with the shipped English (or `code`'s words). */
function marketPage(code = "en") {
  const en = json(`data/i18n/${code}.json`);
  const t = (key, vars) => String(key.split(".").reduce((o, k) => (o || {})[k], en)).replace(/\{\{(\w+)\}\}/g, (_, v) => vars[v]);
  const context = vm.createContext({ window: {}, i18n: { t }, console });
  vm.runInContext(fs.readFileSync(path.join(ROOT, "web/pages/colony-market.js"), "utf8"), context);
  return context.window.ColonyMarket;
}

// The app's half is `a_number_is_said_as_the_website_says_it` in src/gui/pages/colony/market.rs.
test("the website says a number as the app does: both are held to one list", () => {
  const page = marketPage();
  const shown = json("scripts/tests/fixtures/market/shown.json");
  for (const [n, want] of shown.amounts) assert.strictEqual(page.big(n), want);
  const chinese = marketPage("zh");
  for (const [n, want] of shown.amounts_zh) assert.strictEqual(chinese.big(n), want);
  for (const [n, want] of shown.dollars) assert.strictEqual(page.dollars(n), want);
  for (const [n, want] of shown.printed) assert.strictEqual(page.printedNumber(n), want);
});

// The app's half is `tables_go_under_the_shortest_column`, with the same answers.
test("the website puts each table under the shortest column, as the app does", () => {
  const columns = (...a) => JSON.parse(JSON.stringify(marketPage().columns(...a)));
  assert.deepStrictEqual(columns([4, 7, 11, 14, 2], 1), [[0, 1, 2, 3, 4]]);
  assert.deepStrictEqual(columns([4, 7, 11, 14, 2], 2), [[0, 2, 4], [1, 3]]);
  assert.deepStrictEqual(columns([4, 7, 11, 14, 2], 3), [[0, 3], [1, 4], [2]]);
});
