// scripts/fetch-overture.js: one area's part of an Overture release, over a small release of its own on
// 127.0.0.1 (two files of three blocks each, their footers written here in Thrift's compact protocol).
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const http = require("http");
const { readThrift, rowGroups, thinPlaces, plan, fetchAll, COLUMNS } = require("../fetch-overture.js");

// ── A Thrift compact writer, as small as the footers here need ──
const varint = (n) => {
  const out = [];
  for (let v = BigInt(n); ; v >>= 7n) {
    if (v < 128n) return Buffer.from([...out, Number(v)]);
    out.push(Number(v & 127n) | 128);
  }
};
const int = (n) => ({ type: 6, body: varint(BigInt(n) * 2n) });
const bin = (b) => ({ type: 8, body: Buffer.concat([varint(b.length), Buffer.from(b)]) });
const list = (type, items) => ({ type: 9, body: Buffer.concat([items.length < 15 ? Buffer.from([(items.length << 4) | type]) : Buffer.concat([Buffer.from([0xf0 | type]), varint(items.length)]), ...items.map((i) => i.body)]) });
const struct = (fields) => {
  let last = 0;
  const parts = Object.entries(fields).map(([id, v]) => {
    const head = Buffer.from([((id - last) << 4) | v.type]);
    last = Number(id);
    return Buffer.concat([head, v.body]);
  });
  return { type: 12, body: Buffer.concat([...parts, Buffer.from([0])]) };
};
const f64 = (v) => {
  const b = Buffer.alloc(8);
  b.writeDoubleLE(v);
  return b;
};

/** The columns of a block here, 10 bytes each: the wanted ones lie in two runs, with others around them. */
const [SOURCES, REST] = [COLUMNS.building.slice(0, 2), COLUMNS.building.slice(2)];
const NAMES = ["id", ...SOURCES, "names.primary", ...REST, "version", "bbox.xmin", "bbox.xmax", "bbox.ymin", "bbox.ymax"];
const BLOCK = NAMES.length * 10;
const KEPT = COLUMNS.building.length * 10;

/** A parquet-shaped file: each block's wanted columns are filled with its letter, the others with "-". */
function file(blocks) {
  let at = 4;
  const bodies = [Buffer.from("PAR1")];
  const groups = blocks.map(({ letter, rows, box }) => {
    const [w, s, e, n] = box;
    const columns = NAMES.map((name) => {
      const meta = { 1: int(5), 3: list(8, name.split(".").map((p) => bin(p))), 7: int(10), 9: int(at + 2), 11: int(at) };
      const range = { "bbox.x": [w, e], "bbox.y": [s, n] }[name.slice(0, 6)];
      if (range) meta[12] = struct({ 5: bin(f64(range[1])), 6: bin(f64(range[0])) });
      at += 10;
      bodies.push(Buffer.alloc(10, COLUMNS.building.includes(name) ? letter : "-"));
      return struct({ 3: struct(meta) });
    });
    return struct({ 1: list(12, columns), 3: int(rows) });
  });
  const footer = struct({ 1: int(2), 4: list(12, groups) }).body;
  const size = Buffer.alloc(4);
  size.writeUInt32LE(footer.length);
  return Buffer.concat([...bodies, footer, size, Buffer.from("PAR1")]);
}

const AREA = [-125, 45, -117, 49];
const FILES = {
  "a.parquet": { box: [-180, 40, -120, 70], bytes: file([
    { letter: "x", rows: 100, box: [-180, 40, -130, 70] },
    { letter: "y", rows: 60, box: [-126, 46, -124, 47] },
    { letter: "z", rows: 80, box: [-124, 48, -120, 48.5] },
  ]) },
  "b.parquet": { box: [0, 40, 10, 50], bytes: file([{ letter: "q", rows: 40, box: [0, 40, 10, 50] }]) },
};

/** The release on 127.0.0.1; `asked` lists every range that was read. */
async function release(t) {
  const asked = [];
  const server = http.createServer((req, res) => {
    const host = `http://127.0.0.1:${server.address().port}`;
    const name = path.posix.basename(req.url);
    const json = (o) => res.writeHead(200).end(JSON.stringify(o));
    if (name === "collection.json") {
      return json({
        license: "ODbL-1.0",
        extent: { spatial: { bbox: [[-180, -90, 180, 90], ...Object.values(FILES).map((f) => f.box)] } },
        links: [{ rel: "root", href: "x" }, ...Object.keys(FILES).map((n) => ({ rel: "item", href: `${host}/r/buildings/building/${n}.json` }))],
      });
    }
    const of = FILES[name.replace(/\.json$/, "")];
    if (!of) return res.writeHead(404).end();
    if (name.endsWith(".json")) return json({ assets: { aws: { href: `${host}/${name.replace(/\.json$/, "")}`, "file:size": of.bytes.length } } });
    const m = /^bytes=(\d+)-(\d+)$/.exec(req.headers.range || "");
    if (!m) return res.writeHead(200).end(of.bytes);
    if (req.headers["if-match"] && req.headers["if-match"] !== '"v1"') return res.writeHead(412).end();
    asked.push(`${name} ${m[1]}-${m[2]}`);
    res.writeHead(206, { ETag: '"v1"' }).end(of.bytes.subarray(Number(m[1]), Number(m[2]) + 1));
  });
  await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
  t.after(() => server.close());
  return { stac: `http://127.0.0.1:${server.address().port}`, asked };
}
const WHAT = { release: "r", theme: "buildings", type: "building", bbox: AREA };
/** Where block `n` starts in its file, and its two runs of wanted columns as the server is asked for them. */
const starts = (n) => 4 + n * BLOCK;
const runs = (n) => [[1, SOURCES], [4, REST]].map(([skip, of]) => `a.parquet ${starts(n) + skip * 10}-${starts(n) + (skip + of.length) * 10 - 1}`);

/** A folder of the map pack builder's report, holding these rows. */
function report(t, rows) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "fetch-overture-report-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  fs.writeFileSync(path.join(dir, "f00-0.hmpack.csv"), ["lat,lon,built_up_km2,buildings,road_km", ...rows.map((r) => r.join(","))].join("\n") + "\n");
  return dir;
}

test("a footer says where each wanted column lies and what box its block covers", () => {
  const bytes = FILES["a.parquet"].bytes;
  const n = bytes.readUInt32LE(bytes.length - 8);
  const footer = bytes.subarray(bytes.length - 8 - n, bytes.length - 8);
  const groups = rowGroups(footer, ["geometry", "height"]);
  const at = (name) => starts(1) + NAMES.indexOf(name) * 10;
  assert.deepStrictEqual(groups[1], {
    n: 1,
    columns: [{ name: "height", start: at("height"), bytes: 10, at: 0 }, { name: "geometry", start: at("geometry"), bytes: 10, at: 10 }],
    bytes: 20,
    rows: 60,
    bbox: [-126, 46, -124, 47],
  });
  assert.strictEqual(groups.length, 3);
  assert.strictEqual(rowGroups(footer)[0].columns.length, NAMES.length, "without a list, every column");
  assert.throws(() => rowGroups(footer, ["geometry", "windows"]), /has no column windows/);
  assert.throws(() => readThrift(bytes.subarray(bytes.length - 8 - n, bytes.length - 20)), /cut short/);
});

test("the plan counts only the blocks that touch the area, and reads only footers", async (t) => {
  const { stac, asked } = await release(t);
  const p = await plan({ stac, ...WHAT });
  assert.deepStrictEqual([p.files.length, p.blocks, p.bytes, p.rows], [1, 2, 2 * KEPT, 140]);
  assert.strictEqual(asked.length, 2, `the file's last 8 bytes and its footer, nothing else: ${asked}`);
  assert.ok(asked.every((a) => Number(a.split(" ")[1].split("-")[0]) >= starts(3)), "no block of data was read");
});

test("with a report, only the blocks near places that lack houses", async (t) => {
  // Two towns with 900 houses a km2 (the middle one), one near block z that lacks 1,000; near block y a
  // place that lacks 45, and one with no road at all (past the edge of the extract).
  const dir = report(t, [[48.2, -118, 5, 4500, 90], [48.8, -117.5, 4, 3600, 80], [48.2, -122, 2, 800, 60], [46.5, -125, 0.1, 45, 9], [46.6, -125, 9, 0, 0]]);
  const thin = thinPlaces(dir, 50);
  assert.deepStrictEqual([thin.typical, thin.boxes.length], [900, 1]);
  assert.ok(Math.abs(thin.share - 1000 / 1045) < 1e-9, `${thin.share}`);
  const { stac } = await release(t);
  const groups = async (th) => (await plan({ stac, ...WHAT, thin: th })).files.flatMap((f) => f.groups.map((g) => g.n));
  assert.deepStrictEqual(await groups(thin), [2]);
  assert.deepStrictEqual(await groups(thinPlaces(dir, 40)), [1, 2]);
  assert.throws(() => thinPlaces(report(t, [[48, -120, 0.5, 10, 4]]), 50), /no town/);
});

test("the wanted columns land byte for byte with their index and the credit, and a stopped run goes on", async (t) => {
  const { stac, asked } = await release(t);
  const out = fs.mkdtempSync(path.join(os.tmpdir(), "fetch-overture-"));
  t.after(() => fs.rmSync(out, { recursive: true, force: true }));
  const p = await plan({ stac, ...WHAT });
  const go = () => fetchAll(p, { out, ...WHAT, today: "2026-12-26", say: () => {} });
  await go();
  assert.strictEqual(fs.readFileSync(path.join(out, "a.parquet.rg001.bin"), "utf8"), "y".repeat(KEPT));
  assert.strictEqual(fs.readFileSync(path.join(out, "a.parquet.rg002.bin"), "utf8"), "z".repeat(KEPT));
  const index = JSON.parse(fs.readFileSync(path.join(out, "index.json"), "utf8"));
  assert.deepStrictEqual(index.blocks.map((b) => [b.file, b.columns.length, b.rows]), [["a.parquet.rg001.bin", COLUMNS.building.length, 60], ["a.parquet.rg002.bin", COLUMNS.building.length, 80]]);
  assert.deepStrictEqual(asked.slice(2), [...runs(1), ...runs(2)], "two runs a block, and none of the other columns");
  const readme = fs.readFileSync(path.join(out, "README.md"), "utf8");
  for (const word of ["ODbL-1.0", "\u00a9 OpenStreetMap contributors, Overture Maps Foundation", "fetched 2026-12-26", "roof_shape"]) assert.ok(readme.includes(word), `the README says ${word}`);
  // Again with one block spoiled: only that one is read once more.
  fs.writeFileSync(path.join(out, "a.parquet.rg002.bin"), "spoiled");
  asked.length = 0;
  await go();
  assert.deepStrictEqual(asked, runs(2));
  assert.strictEqual(fs.readFileSync(path.join(out, "a.parquet.rg002.bin"), "utf8"), "z".repeat(KEPT));
});

test("a file that changed since the plan is refused, not mixed", async (t) => {
  const { stac } = await release(t);
  const out = fs.mkdtempSync(path.join(os.tmpdir(), "fetch-overture-"));
  t.after(() => fs.rmSync(out, { recursive: true, force: true }));
  const p = await plan({ stac, ...WHAT });
  for (const f of p.files) f.etag = '"v0"';
  await assert.rejects(fetchAll(p, { out, ...WHAT, today: "2026-12-26", say: () => {} }), /answered 412/);
});
