#!/usr/bin/env node
// Posts one piece of news to the places in docs/outreach/news/channels.json (today: our Telegram group's Welcome topic).
//
// The operator, 2026-12-27: "how can we add auto update posts to it? That way when we have cool stuff to show or an
// update lands or something it shows up in there."
//
//   node scripts/post-news.js <folder> [--dry]          a folder with post.txt and up to four pictures
//   node scripts/post-news.js --text "words" [--dry]    words alone (the release's own line)
//   node scripts/post-news.js --check                   asks whether the bot is there and may write; posts nothing
//
// A place's token comes from the environment variable its entry names, never from a file, and is never printed.
// No token: the script says so and leaves that place out, so a copy of this project without a bot still releases.
// `**bold**` becomes bold; everything else is sent as it is written.
"use strict";
const fs = require("fs");
const path = require("path");

const CAPTION = 1024; // Telegram's own limits, in characters
const MESSAGE = 4096;
const PICTURES = 4; // ours: more than four are never looked at
const PICTURE_BYTES = 10 * 1024 * 1024;

const html = (text) =>
  text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/\*\*([^*\n]+)\*\*/g, "<b>$1</b>");

/** Reads a post's folder: its words and its pictures, or throws what is wrong with it. */
function readPost(folder) {
  const text = fs.readFileSync(path.join(folder, "post.txt"), "utf8").replace(/\r\n/g, "\n").trim();
  const pictures = fs.readdirSync(folder).filter((f) => /\.(jpe?g|png)$/i.test(f)).sort().map((f) => path.join(folder, f));
  if (!text) throw new Error("post.txt is empty");
  if (pictures.length > PICTURES) throw new Error(`${pictures.length} pictures; a post has at most ${PICTURES}`);
  for (const p of pictures) if (fs.statSync(p).size > PICTURE_BYTES) throw new Error(`${path.basename(p)} is over 10 MB`);
  return check({ text, pictures });
}

function check(post) {
  if (post.text.length > MESSAGE) throw new Error(`${post.text.length} characters; a post has at most ${MESSAGE}`);
  return post;
}

/** The calls one post takes at Telegram: [method, fields, pictures]. */
function telegramCalls(place, { text, pictures }) {
  const where = { chat_id: place.chat, ...(place.topic ? { message_thread_id: String(place.topic) } : {}) };
  const words = ["sendMessage", { ...where, text: html(text), parse_mode: "HTML", link_preview_options: '{"is_disabled":true}' }, []];
  if (!pictures.length) return [words];
  const under = text.length <= CAPTION; // the words stand under the first picture when they fit there
  const caption = under ? { caption: html(text), parse_mode: "HTML" } : {};
  const shown = pictures.length === 1
    ? ["sendPhoto", { ...where, ...caption, photo: "attach://p0" }, pictures]
    : ["sendMediaGroup", { ...where, media: JSON.stringify(pictures.map((_, i) => ({ type: "photo", media: `attach://p${i}`, ...(i ? {} : caption) }))) }, pictures];
  return under ? [shown] : [words, shown];
}

async function call(api, token, [method, fields, pictures]) {
  const form = new FormData();
  for (const [name, value] of Object.entries(fields)) form.append(name, value);
  if (!Object.keys(fields).length) form.append("no", "fields"); // an empty form is no form at all
  pictures.forEach((p, i) => form.append(`p${i}`, new Blob([fs.readFileSync(p)]), path.basename(p)));
  let answer;
  try {
    const got = await fetch(`${api}/bot${token}/${method}`, { method: "POST", body: form, signal: AbortSignal.timeout(60000) });
    answer = await got.json();
  } catch (e) {
    throw new Error(`${method}: ${String(e.message).split(token).join("(token)")}`); // an error can name the address, the token in it
  }
  if (!answer.ok) throw new Error(`${method}: ${answer.description}`);
  return answer.result;
}

/** Who the bot is, which group it writes to and whether it is in it. Three questions, no message. */
async function look(api, token, place) {
  const bot = await call(api, token, ["getMe", {}, []]);
  const chat = await call(api, token, ["getChat", { chat_id: place.chat }, []]);
  const member = await call(api, token, ["getChatMember", { chat_id: place.chat, user_id: String(bot.id) }, []]);
  if (["left", "kicked"].includes(member.status) || member.can_send_messages === false) throw new Error(`@${bot.username} may not write in "${chat.title}" (${member.status})`);
  return `@${bot.username} is in "${chat.title}" (${member.status})${place.topic && !chat.is_forum ? ", but the group has no topics" : ""}`;
}

async function main(args, env = process.env, say = console.log) {
  const dry = args.includes("--dry");
  const rest = args.filter((a) => a !== "--dry");
  const asks = rest.length === 1 && rest[0] === "--check";
  const usage = 'usage: node scripts/post-news.js <folder> [--dry]   or   --text "words" [--dry]   or   --check';
  if (rest[0] === "--text" ? rest.length !== 2 || !rest[1].trim() : rest.length !== 1) throw new Error(usage);
  const post = asks ? { text: "", pictures: [] } : rest[0] === "--text" ? check({ text: rest[1].trim(), pictures: [] }) : readPost(rest[0]);
  const file = env.NEWS_CHANNELS || path.join(__dirname, "..", "docs", "outreach", "news", "channels.json");
  let sent = 0;
  for (const place of JSON.parse(fs.readFileSync(file, "utf8"))) {
    if (place.kind !== "telegram") throw new Error(`${place.id}: no way to post to a "${place.kind}"`);
    const calls = telegramCalls(place, post);
    if (dry && !asks) {
      for (const [method, fields, pictures] of calls) say(`${place.id}: ${method} ${JSON.stringify(fields)} ${pictures.map((p) => path.basename(p)).join(", ")}`);
      continue;
    }
    const token = env[place.token_env];
    if (!token) {
      say(`${place.id}: no ${place.token_env}, nothing posted there`);
      continue;
    }
    const api = env.TELEGRAM_API || "https://api.telegram.org";
    if (asks) {
      say(`${place.id}: ${await look(api, token.trim(), place)}`);
      continue;
    }
    for (const one of calls) await call(api, token.trim(), one);
    say(`${place.id}: posted`);
    sent += 1;
  }
  return sent;
}

module.exports = { html, readPost, telegramCalls, main };
if (require.main === module) main(process.argv.slice(2)).catch((e) => { console.error(`post-news: ${e.message}`); process.exit(1); });
