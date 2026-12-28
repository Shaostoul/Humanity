// scripts/post-news.js against a stand-in for Telegram on 127.0.0.1: what goes out, where to, and what never does.
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const http = require("http");
const os = require("os");
const path = require("path");
const { html, telegramCalls, main } = require("../post-news.js");

const TOKEN = "123:not-a-real-token";

function folder(t, words, pictures = []) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "post-news-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  fs.writeFileSync(path.join(dir, "post.txt"), words);
  for (const p of pictures) fs.writeFileSync(path.join(dir, p), "picture " + p);
  return dir;
}

async function telegram(t, answer = { ok: true }) { // one answer for everything, or one for each method
  const got = [];
  const server = http.createServer((req, res) => {
    let body = "";
    req.on("data", (d) => (body += d)).on("end", () => {
      got.push({ url: req.url, body });
      res.end(JSON.stringify("ok" in answer ? answer : { ok: true, result: answer[req.url.split("/").pop()] }));
    });
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  t.after(() => server.close());
  return { got, env: { TELEGRAM_BOT: TOKEN, TELEGRAM_API: `http://127.0.0.1:${server.address().port}` } };
}

test("words alone go to the Welcome topic, with no preview card", async (t) => {
  const { got, env } = await telegram(t);
  assert.equal(await main(["--text", "**New:** a < b & c"], env, () => {}), 1);
  assert.equal(got.length, 1);
  assert.equal(got[0].url, `/bot${TOKEN}/sendMessage`);
  for (const part of ["@unitedhumanityus", "1422", "<b>New:</b> a &lt; b &amp; c", '{"is_disabled":true}']) assert.ok(got[0].body.includes(part), part);
});

test("pictures go in the order of their names, the words under the first", async (t) => {
  const { got, env } = await telegram(t);
  const dir = folder(t, "The ship is in.\r\n", ["2.png", "1.jpg", "notes.md"]);
  await main([dir], env, () => {});
  assert.equal(got.length, 1);
  assert.equal(got[0].url, `/bot${TOKEN}/sendMediaGroup`);
  assert.ok(got[0].body.indexOf("picture 1.jpg") < got[0].body.indexOf("picture 2.png"));
  assert.ok(got[0].body.includes('"caption":"The ship is in."') && !got[0].body.includes("notes.md"));
});

test("a text too long for a caption goes first, by itself", () => {
  const calls = telegramCalls({ chat: "@x" }, { text: "a".repeat(1025), pictures: ["one.jpg"] });
  assert.deepEqual(calls.map((c) => c[0]), ["sendMessage", "sendPhoto"]);
  assert.ok(!("caption" in calls[1][1]) && !("message_thread_id" in calls[0][1]));
  assert.deepEqual(telegramCalls({ chat: "@x" }, { text: "a".repeat(1024), pictures: ["one.jpg"] }).map((c) => c[0]), ["sendPhoto"]);
});

test("without a token nothing is sent, and it says so", async (t) => {
  const { got, env } = await telegram(t);
  const said = [];
  assert.equal(await main(["--text", "hello"], { TELEGRAM_API: env.TELEGRAM_API }, (s) => said.push(s)), 0);
  assert.equal(got.length, 0);
  assert.match(said.join(), /no TELEGRAM_BOT, nothing posted/);
});

test("--dry shows the post, sends nothing and never shows the token", async (t) => {
  const { got, env } = await telegram(t);
  const said = [];
  await main([folder(t, "hello", ["a.png"]), "--dry"], env, (s) => said.push(s));
  assert.equal(got.length, 0);
  assert.ok(said.join().includes("sendPhoto") && !said.join().includes(TOKEN));
});

test("--check asks who and where, and posts nothing", async (t) => {
  const there = { getMe: { id: 7, username: "HumanityOSbot" }, getChat: { title: "HumanityOS", is_forum: true }, getChatMember: { status: "member" } };
  const { got, env } = await telegram(t, there);
  const said = [];
  assert.equal(await main(["--check"], env, (s) => said.push(s)), 0);
  assert.deepEqual(got.map((g) => g.url.split("/").pop()), ["getMe", "getChat", "getChatMember"]);
  assert.match(said.join(), /@HumanityOSbot is in "HumanityOS" \(member\)$/);
  there.getChatMember = { status: "left" };
  await assert.rejects(main(["--check"], env, () => {}), /may not write in "HumanityOS" \(left\)/);
});

test("a refusal and a lost connection both stop with words that keep the token to themselves", async (t) => {
  const { env } = await telegram(t, { ok: false, description: "Bad Request: chat not found" });
  await assert.rejects(main(["--text", "hello"], env, () => {}), /chat not found/);
  const gone = { ...env, TELEGRAM_API: "http://127.0.0.1:1" };
  await assert.rejects(main(["--text", "hello"], gone, () => {}), (e) => /sendMessage/.test(e.message) && !e.message.includes(TOKEN));
});

test("a post with five pictures, no words or no folder is refused", async (t) => {
  const { got, env } = await telegram(t);
  for (const args of [[folder(t, "x", ["1.png", "2.png", "3.png", "4.png", "5.png"])], [folder(t, " \n")], ["--text", " "], [], ["--text", "a".repeat(4097)]])
    await assert.rejects(main(args, env, () => {}));
  assert.equal(got.length, 0);
  assert.equal(html("**a** <b>"), "<b>a</b> &lt;b&gt;");
});
