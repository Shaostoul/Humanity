// scripts/fetch-overture.js: one area's part of an Overture release, over a small release of its own on
// 127.0.0.1 (two files of three blocks each, their footers written here in Thrift's compact protocol).
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const http = require("http");
const { readThrift, rowGroups, plan, fetchAll } = require("../fetch-overture.js");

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

/** A parquet-shaped file whose blocks are filled with their own letter. */
function file(blocks) {
  let at = 4;
  const bodies = [Buffer.from("PAR1")];
  const groups = blocks.map(({ letter, bytes, box }) => {
    const [w, s, e, n] = box;
    const names = [["id", null], ["bbox.xmin", [w, e]], ["bbox.xmax", [w, e]], ["bbox.ymin", [s, n]], ["bbox.ymax", [s, n]]];
    const each = bytes / names.length;
    const columns = names.map(([name, range]) => {
      const meta = { 1: int(5), 3: list(8, name.split(".").map((p) => bin(p))), 7: int(each), 9: int(at + 2), 11: int(at) };
      if (range) meta[12] = struct({ 5: bin(f64(range[1])), 6: bin(f64(range[0])) });
      at += each;
      return struct({ 3: struct(meta) });
    });
    bodies.push(Buffer.alloc(bytes, letter));
    return struct({ 1: list(12, columns), 3: int(bytes / 5) });
  });
  const footer = struct({ 1: int(2), 4: list(12, groups) }).body;
  const size = Buffer.alloc(4);
  size.writeUInt32LE(footer.length);
  return Buffer.concat([...bodies, footer, size, Buffer.from("PAR1")]);
}

const AREA = [-125, 45, -117, 49];
const FILES = {
  "a.parquet": { box: [-180, 40, -120, 70], bytes: file([
    { letter: "x", bytes: 500, box: [-180, 40, -130, 70] },
    { letter: "y", bytes: 300, box: [-126, 46, -124, 47] },
    { letter: "z", bytes: 400, box: [-124, 48, -120, 48.5] },
  ]) },
  "b.parquet": { box: [0, 40, 10, 50], bytes: file([{ letter: "q", bytes: 200, box: [0, 40, 10, 50] }]) },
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

test("a footer says where each block lies and what box it covers", () => {
  const bytes = FILES["a.parquet"].bytes;
  const n = bytes.readUInt32LE(bytes.length - 8);
  const groups = rowGroups(bytes.subarray(bytes.length - 8 - n, bytes.length - 8));
  assert.deepStrictEqual(groups[1], { n: 1, start: 504, bytes: 300, rows: 60, bbox: [-126, 46, -124, 47] });
  assert.strictEqual(groups.length, 3);
  assert.throws(() => readThrift(bytes.subarray(bytes.length - 8 - n, bytes.length - 20)), /cut short/);
});

test("the plan counts only the blocks that touch the area, and reads only footers", async (t) => {
  const { stac, asked } = await release(t);
  const p = await plan({ stac, ...WHAT });
  assert.deepStrictEqual([p.files.length, p.blocks, p.bytes, p.rows], [1, 2, 700, 140]);
  assert.strictEqual(asked.length, 2, `the file's last 8 bytes and its footer, nothing else: ${asked}`);
  assert.ok(asked.every((a) => Number(a.split(" ")[1].split("-")[0]) >= 1204), "no block of data was read");
});

test("the blocks land byte for byte with their index and the credit, and a stopped run goes on", async (t) => {
  const { stac, asked } = await release(t);
  const out = fs.mkdtempSync(path.join(os.tmpdir(), "fetch-overture-"));
  t.after(() => fs.rmSync(out, { recursive: true, force: true }));
  const p = await plan({ stac, ...WHAT });
  const go = () => fetchAll(p, { out, ...WHAT, today: "2026-12-26", say: () => {} });
  await go();
  assert.strictEqual(fs.readFileSync(path.join(out, "a.parquet.rg001.bin"), "utf8"), "y".repeat(300));
  assert.strictEqual(fs.readFileSync(path.join(out, "a.parquet.rg002.bin"), "utf8"), "z".repeat(400));
  const index = JSON.parse(fs.readFileSync(path.join(out, "index.json"), "utf8"));
  assert.deepStrictEqual(index.blocks.map((b) => [b.file, b.start, b.rows]), [["a.parquet.rg001.bin", 504, 60], ["a.parquet.rg002.bin", 804, 80]]);
  const readme = fs.readFileSync(path.join(out, "README.md"), "utf8");
  for (const word of ["ODbL-1.0", "\u00a9 OpenStreetMap contributors, Overture Maps Foundation", "fetched 2026-12-26"]) assert.ok(readme.includes(word), `the README says ${word}`);
  // Again with one block spoiled: only that one is read once more.
  fs.writeFileSync(path.join(out, "a.parquet.rg002.bin"), "spoiled");
  asked.length = 0;
  await go();
  assert.deepStrictEqual(asked, ["a.parquet 804-1203"]);
  assert.strictEqual(fs.readFileSync(path.join(out, "a.parquet.rg002.bin"), "utf8"), "z".repeat(400));
});

test("a file that changed since the plan is refused, not mixed", async (t) => {
  const { stac } = await release(t);
  const out = fs.mkdtempSync(path.join(os.tmpdir(), "fetch-overture-"));
  t.after(() => fs.rmSync(out, { recursive: true, force: true }));
  const p = await plan({ stac, ...WHAT });
  for (const f of p.files) f.etag = '"v0"';
  await assert.rejects(fetchAll(p, { out, ...WHAT, today: "2026-12-26", say: () => {} }), /answered 412/);
});
