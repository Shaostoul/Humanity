#!/usr/bin/env node
// Fetch one area's part of an Overture Maps theme (docs/design/whole-earth-maps.md, "A whole state"):
// the buildings OpenStreetMap does not have yet, for the map pack builder.
//
//   node scripts/fetch-overture.js --bbox "-124.9,45.5,-116.9,49.05" --report E:/HumanityOS/map-packs/report --out E:/HumanityOS/maps-src/overture-wa
//   node scripts/fetch-overture.js ... --fetch
//
// Without --fetch it only says what it would fetch and how big that is: it reads the release's public index
// (which file covers which box) and, of the few files that touch the area, the footer, which says where
// in the file each block of rows (a row group) lies and what box it covers. With --fetch it does the same
// sum again, stops if it comes to more than --limit-mb (450 unless said otherwise), and then reads the
// blocks that touch the area with range requests: of 277.7 GB of buildings a state is a few hundred
// megabytes. Nothing is ever run or unpacked here: the bytes are kept as Overture published them.
//
// Two things keep it small. Of each block it takes only the columns the builder needs (COLUMNS below):
// the shape, the heights and floors, the kind, the roof, and which source a building came from. And with
// --report <folder>, the map pack builder's own report on the area, it takes only the blocks near places
// where OpenStreetMap lacks houses: at least --lacks (50) fewer than a typical town of the area has on as
// much built-up ground. Without --report, every block that touches the box.
//
// What lands in --out: `<file>.footer.bin` (the file's own footer), `<file>.rg<n>.bin` (one block's
// columns, one after the other, byte for byte), `index.json` (where each column lies here and in its file,
// the block's rows, box and SHA-256) and `README.md` (the release, its date, the licence and the credit
// line). A stopped run goes on where it was.
"use strict";
const fs = require("fs");
const path = require("path");
const crypto = require("crypto");

const STAC = "https://stac.overturemaps.org";
const CREDIT = { buildings: "\u00a9 OpenStreetMap contributors, Overture Maps Foundation" };
const TRIES = 4;
/** The columns to take, by type; every column of a type that is not here. */
const COLUMNS = {
  building: [
    "sources.list.element.property", "sources.list.element.dataset",
    "level", "height", "min_height", "is_underground", "num_floors", "num_floors_underground", "min_floor",
    "subtype", "class", "facade_color", "facade_material",
    "roof_material", "roof_shape", "roof_direction", "roof_orientation", "roof_color", "roof_height",
    "geometry",
  ],
};
/** From the middle of one of the report's areas to its farthest corner, at most. */
const AREA_KM = 9;
/** An area with this much built-up ground (km2) holds a town: the houses of smaller ones say little. */
const TOWN_KM2 = 2;

/** Read one struct of Thrift's compact protocol: `{fieldId: value}`, a list as an array, binary as a Buffer. */
function readThrift(buf, pos = 0) {
  const varint = () => {
    let v = 0n;
    for (let shift = 0n; ; shift += 7n) {
      if (pos >= buf.length) throw new Error("a parquet footer cut short");
      const b = buf[pos++];
      v |= BigInt(b & 127) << shift;
      if (!(b & 128)) return v;
    }
  };
  const zigzag = () => {
    const v = varint();
    return Number((v >> 1n) ^ -(v & 1n));
  };
  const value = (type) => {
    switch (type) {
      case 1: return true;
      case 2: return false;
      case 3: return buf.readInt8(pos++);
      case 4: case 5: case 6: return zigzag();
      case 7: pos += 8; return buf.readDoubleLE(pos - 8);
      case 8: {
        const n = Number(varint());
        if (pos + n > buf.length) throw new Error("a parquet footer cut short");
        pos += n;
        return buf.subarray(pos - n, pos);
      }
      case 9: case 10: {
        const head = buf[pos++];
        const n = head >> 4 === 15 ? Number(varint()) : head >> 4;
        const of = head & 15;
        // In a list a boolean is a byte of its own (1 true, 2 false), not part of the header.
        return Array.from({ length: n }, () => (of === 1 || of === 2 ? buf[pos++] === 1 : value(of)));
      }
      case 11: {
        const n = Number(varint());
        const kinds = n ? buf[pos++] : 0;
        return Array.from({ length: n }, () => [value(kinds >> 4), value(kinds & 15)]);
      }
      case 12: return struct();
      default: throw new Error(`a parquet footer with an unknown field type ${type}`);
    }
  };
  const struct = () => {
    const out = {};
    for (let id = 0; ; ) {
      const head = buf[pos++];
      if (head === undefined) throw new Error("a parquet footer cut short");
      if (head === 0) return out;
      id = head >> 4 ? id + (head >> 4) : zigzag();
      out[id] = value(head & 15);
    }
  };
  return struct();
}

/** A parquet footer's row groups: where each wanted column lies in the file, the group's rows, and the box its `bbox` column covers. */
function rowGroups(footer, wanted) {
  const meta = readThrift(footer);
  return meta[4].map((rg, n) => {
    const columns = [];
    const box = {};
    for (const column of rg[1]) {
      const m = column[3];
      // The dictionary page comes before the data pages when there is one.
      const start = Math.min(m[9], m[11] || Infinity);
      const name = m[3].map(String).join(".");
      if (!wanted || wanted.includes(name)) columns.push({ name, start, bytes: m[7] });
      if (name.startsWith("bbox.") && m[12]) {
        const num = (b) => (b ? (m[1] === 4 ? b.readFloatLE(0) : b.readDoubleLE(0)) : undefined);
        box[name.slice(5)] = { min: num(m[12][6]), max: num(m[12][5]) };
      }
    }
    const b = [box.xmin?.min, box.ymin?.min, box.xmax?.max, box.ymax?.max];
    if (b.some((v) => typeof v !== "number")) throw new Error(`row group ${n} does not say what box it covers`);
    const lost = (wanted || []).filter((w) => !columns.some((c) => c.name === w));
    if (lost.length) throw new Error(`row group ${n} has no column ${lost.join(", ")}`);
    columns.sort((x, y) => x.start - y.start);
    let bytes = 0;
    for (const c of columns) {
      c.at = bytes;
      bytes += c.bytes;
    }
    return { n, columns, bytes, rows: rg[3], bbox: b };
  });
}

/** The map pack builder's report on an area (a CSV a pack: lat,lon,built_up_km2,buildings,road_km): the
 * boxes of the places that lack `lacks` houses or more, against the middle one of the area's towns. */
function thinPlaces(folder, lacks) {
  const rows = fs.readdirSync(folder).filter((f) => f.endsWith(".csv")).flatMap((f) => fs.readFileSync(path.join(folder, f), "utf8").trim().split(/\r?\n/).slice(1));
  // No road at all: past the edge of the OpenStreetMap extract, or nobody lives there.
  const places = rows.map((r) => r.split(",").map(Number)).filter((r) => r[4] > 0);
  const towns = places.filter((r) => r[2] >= TOWN_KM2).map((r) => r[3] / r[2]).sort((a, b) => a - b);
  if (!towns.length) throw new Error(`${folder}: no town in the report`);
  const typical = towns[towns.length >> 1];
  const thin = places.filter((r) => typical * r[2] - r[3] >= lacks);
  const [dLat, all] = [AREA_KM / 111.2, places.reduce((s, r) => s + Math.max(0, typical * r[2] - r[3]), 0)];
  const covered = thin.reduce((s, r) => s + typical * r[2] - r[3], 0);
  const boxes = thin.map(([lat, lon]) => {
    const dLon = dLat / Math.cos((lat * Math.PI) / 180);
    return [lon - dLon, lat - dLat, lon + dLon, lat + dLat];
  });
  return { boxes, typical, lacks, share: all ? covered / all : 1 };
}

const touches = (a, b) => a[0] <= b[2] && a[2] >= b[0] && a[1] <= b[3] && a[3] >= b[1];

async function get(url, headers = {}, want = 200) {
  for (let i = 1; ; i++) {
    let why;
    try {
      const r = await fetch(url, { headers });
      if (r.status === want) return { body: Buffer.from(await r.arrayBuffer()), headers: r.headers };
      await r.body?.cancel();
      why = `answered ${r.status}`;
      // The file changed under us, or is not there: asking again changes nothing.
      if (r.status < 500 && r.status !== 429) throw Object.assign(new Error(`${url} ${why}`), { final: true });
    } catch (e) {
      if (e.final) throw e;
      why = e.message;
    }
    if (i === TRIES) throw new Error(`${url}: ${why} (${TRIES} tries)`);
    await new Promise((ok) => setTimeout(ok, 500 * 2 ** i));
  }
}

/** Bytes `start` to `end` (not included) of a file, all from the same version of it (its ETag). */
async function range(url, start, end, etag) {
  const { body, headers } = await get(url, { Range: `bytes=${start}-${end - 1}`, ...(etag ? { "If-Match": etag } : {}) }, 206);
  if (body.length !== end - start) throw new Error(`${url}: ${body.length} bytes came of ${end - start}`);
  return { body, etag: headers.get("etag") };
}

/** What to fetch: the release's files that touch the box, each with its footer and the blocks that do. */
async function plan({ stac = STAC, release, theme, type, bbox, thin }) {
  const at = `${stac}/${release}/${theme}/${type}/collection.json`;
  const collection = JSON.parse((await get(at)).body);
  const items = collection.links.filter((l) => l.rel === "item");
  // The first box is the whole theme's; then one for each file, in the items' order.
  const boxes = collection.extent.spatial.bbox.slice(1);
  if (boxes.length !== items.length) throw new Error(`${at}: ${items.length} files but ${boxes.length} boxes`);
  const files = [];
  for (const [i, item] of items.entries()) {
    if (!touches(boxes[i], bbox)) continue;
    const asset = JSON.parse((await get(new URL(item.href, at).href)).body).assets.aws;
    const [url, size] = [asset.href, asset["file:size"]];
    const tail = await range(url, size - 8, size);
    if (tail.body.toString("latin1", 4) !== "PAR1") throw new Error(`${url} is not a parquet file`);
    const footer = await range(url, size - 8 - tail.body.readUInt32LE(0), size - 8, tail.etag);
    const groups = rowGroups(footer.body, COLUMNS[type]).filter((g) => touches(g.bbox, bbox) && (!thin || thin.boxes.some((b) => touches(g.bbox, b))));
    files.push({ name: path.posix.basename(new URL(url).pathname), url, size, etag: tail.etag, footer: footer.body, groups });
  }
  const all = files.flatMap((f) => f.groups);
  return { collection: at, licence: collection.license, files, blocks: all.length, bytes: all.reduce((s, g) => s + g.bytes, 0), rows: all.reduce((s, g) => s + g.rows, 0) };
}

const sha256 = (b) => crypto.createHash("sha256").update(b).digest("hex");

/** One block's columns, one after the other; what lies side by side in the file is one request. */
async function readBlock(f, g) {
  const runs = [];
  for (const c of g.columns) {
    const last = runs[runs.length - 1];
    if (last && last.end === c.start) last.end += c.bytes;
    else runs.push({ start: c.start, end: c.start + c.bytes });
  }
  const parts = [];
  for (const r of runs) parts.push((await range(f.url, r.start, r.end, f.etag)).body);
  return Buffer.concat(parts);
}

function save(file, bytes) {
  fs.writeFileSync(`${file}.part`, bytes);
  fs.renameSync(`${file}.part`, file);
}

/** Fetch what `plan` found into `out`, one block at a time. */
async function fetchAll(p, { out, release, theme, type, bbox, thin, today, say = console.log }) {
  fs.mkdirSync(out, { recursive: true });
  const indexFile = path.join(out, "index.json");
  let before = {};
  try {
    before = Object.fromEntries(JSON.parse(fs.readFileSync(indexFile, "utf8")).blocks.map((b) => [b.file, b]));
  } catch {
    /* the first run */
  }
  const blocks = [];
  // Not reached yet in this run, but here from one before: kept in the index until it is their turn.
  const waiting = new Map(Object.entries(before));
  const index = { release, theme, type, bbox, licence: p.licence, collection: p.collection, files: p.files.map(({ name, url, size, etag }) => ({ name, url, size, etag })), blocks };
  let done = 0;
  for (const f of p.files) {
    save(path.join(out, `${f.name}.footer.bin`), f.footer);
    for (const g of f.groups) {
      const file = `${f.name}.rg${String(g.n).padStart(3, "0")}.bin`;
      const full = path.join(out, file);
      // Kept from a run that was stopped: only if it is the same block of the same version, whole.
      const had = before[file];
      const kept = had && had.etag === f.etag && JSON.stringify(had.columns) === JSON.stringify(g.columns) && fs.existsSync(full) && sha256(fs.readFileSync(full)) === had.sha256;
      if (!kept) save(full, await readBlock(f, g));
      waiting.delete(file);
      blocks.push({ file, of: f.name, etag: f.etag, ...g, sha256: kept ? had.sha256 : sha256(fs.readFileSync(full)) });
      save(indexFile, JSON.stringify({ ...index, blocks: [...blocks, ...waiting.values()] }, null, 1));
      done += g.bytes;
      if (blocks.length % 10 === 0 || blocks.length === p.blocks) say(`${blocks.length} of ${p.blocks} blocks, ${(done / 1e6).toFixed(0)} of ${(p.bytes / 1e6).toFixed(0)} MB`);
    }
  }
  save(indexFile, JSON.stringify(index, null, 1));
  save(path.join(out, "README.md"), readme(p, { release, theme, type, bbox, thin, today }));
}

const nearThin = (t) => `near places that lack ${t.lacks} houses or more (against ${Math.round(t.typical)} per built-up km2, the middle town): ${(t.share * 100).toFixed(1)}% of all it lacks by that estimate`;

function readme(p, { release, theme, type, bbox, thin, today }) {
  return `# Overture Maps: ${theme}, one area

- **What:** the blocks of Overture's \`${theme}/${type}\` data that touch the box ${bbox.join(", ")} (west, south, east,
  north; degrees): ${p.rows.toLocaleString("en-US")} rows in ${p.blocks} blocks, ${(p.bytes / 1e6).toFixed(0)} MB. A block that touches the box is kept
  whole, so some rows lie outside it.${thin ? `
- **Only the blocks** ${nearThin(thin)}.` : ""}
- **Only the columns:** ${COLUMNS[type] ? COLUMNS[type].join(", ") : "all of them"}.
- **Release:** ${release}, fetched ${today} from ${p.collection}
- **Licence:** ${p.licence} (Open Database License 1.0, https://opendatacommons.org/licenses/odbl/1-0/)
- **Credit line, wherever it is shown:** ${CREDIT[theme] || "Overture Maps Foundation"}
- **Fetched by:** \`scripts/fetch-overture.js\` of https://github.com/Shaostoul/Humanity
- **The files:** \`<file>.footer.bin\` is the Parquet file's own footer, \`<file>.rg<n>.bin\` those columns of
  one of its row groups, one after the other, byte for byte; \`index.json\` says where each column lies, here (\`at\`) and
  in the file (\`start\`), with the block's SHA-256.
`;
}

async function main(argv) {
  const opt = { release: "2026-12-16.0", theme: "buildings", type: "building", "limit-mb": "450", lacks: "50" };
  for (let i = 0; i < argv.length; i++) {
    const name = argv[i].replace(/^--/, "");
    if (name === "fetch") opt.fetch = true;
    else if (["release", "theme", "type", "bbox", "report", "lacks", "out", "limit-mb"].includes(name) && argv[i + 1] !== undefined) opt[name] = argv[++i];
    else throw new Error(`unknown argument ${argv[i]} (or it needs a value); see the top of scripts/fetch-overture.js`);
  }
  const bbox = (opt.bbox || "").split(",").map(Number);
  if (bbox.length !== 4 || bbox.some(Number.isNaN) || bbox[0] >= bbox[2] || bbox[1] >= bbox[3]) throw new Error("--bbox west,south,east,north is needed, in degrees");
  if (opt.fetch && !opt.out) throw new Error("--out <folder> is needed with --fetch");
  const thin = opt.report && thinPlaces(opt.report, Number(opt.lacks));
  const p = await plan({ ...opt, bbox, thin });
  for (const f of p.files) console.log(`${f.name}: ${f.groups.length} blocks, ${(f.groups.reduce((s, g) => s + g.bytes, 0) / 1e6).toFixed(0)} MB of ${(f.size / 1e6).toFixed(0)}`);
  console.log(`Overture ${opt.release} ${opt.theme}/${opt.type}: ${p.blocks} blocks, ${(p.bytes / 1e6).toFixed(0)} MB, ${p.rows.toLocaleString("en-US")} rows (${p.licence})`);
  if (thin) console.log(`Only the blocks ${nearThin(thin)}.`);
  if (!opt.fetch) return console.log("Nothing fetched. With --fetch it is.");
  if (p.bytes > Number(opt["limit-mb"]) * 1e6) throw new Error(`that is more than --limit-mb ${opt["limit-mb"]}: nothing fetched`);
  await fetchAll(p, { ...opt, bbox, thin, today: new Date().toISOString().slice(0, 10) });
  console.log(`In ${opt.out}`);
}

module.exports = { readThrift, rowGroups, thinPlaces, plan, fetchAll, touches, COLUMNS };

if (require.main === module) {
  main(process.argv.slice(2)).catch((e) => {
    console.error(`fetch-overture: ${e.message}`);
    process.exit(1);
  });
}
