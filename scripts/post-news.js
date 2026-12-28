#!/usr/bin/env node
// Posts one piece of news to the places in docs/outreach/news/channels.json (our Telegram group's Welcome topic and a channel
// of our Discord server).
//
// The operator, 2026-12-27: "how can we add auto update posts to it? That way when we have cool stuff to show or an
// update lands or something it shows up in there."
//
//   node scripts/post-news.js <folder> [--dry]          a folder with post.txt and up to four pictures
//   node scripts/post-news.js --text "words" [--dry]    words alone (the release's own line)
//   node scripts/post-news.js --check                   asks whether each place can be written to; posts nothing
//   ... --only <id>                                     that one place of the list and no other
//
// A place's key comes from the environment variable its entry names, never from a file, and is never printed: for
// Telegram the bot's token, for Discord the webhook's whole address (whoever has it can post in that channel).
// No key: the script says so and leaves that place out, so a copy of this project without one still releases.
// One place that refuses does not keep the post from the others; the script then ends with what was refused.
// `**bold**` becomes bold; everything else is sent as it is written.
"use strict";
const fs = require("fs");
const path = require("path");

const CAPTION = 1024; // Telegram's own limits, in characters
const MESSAGE = 4096;
const DISCORD_MESSAGE = 2000; // Discord's
const DISCORD_ADDRESS = /^https:\/\/(?:\w+\.)?discord(?:app)?\.com\/api\/webhooks\/\d+\/[\w-]+$/;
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

/** A long text in parts that fit, cut between paragraphs, else between lines, else where the room ends. */
function parts(text, room) {
  const out = [];
  let rest = text;
  while (rest.length > room) {
    const head = rest.slice(0, room + 1);
    const cut = [head.lastIndexOf("\n\n"), head.lastIndexOf("\n"), head.lastIndexOf(" ")].find((at) => at > 0) || room;
    out.push(rest.slice(0, cut).trimEnd());
    rest = rest.slice(cut).trimStart();
  }
  return [...out, rest];
}

/** The messages one post is at Discord: [what it says, pictures]. The pictures stand under the last of them. */
function discordCalls({ text, pictures }) {
  const all = parts(text, DISCORD_MESSAGE);
  // Nobody is ever pinged by a post (no @everyone, no names), and a link shows no preview card.
  return all.map((content, i) => [{ content, allowed_mentions: { parse: [] }, flags: 4 }, i === all.length - 1 ? pictures : []]);
}

/** One request to a Discord webhook: a message, or with none the question who it is. */
async function discord(address, message = null) {
  const ask = { signal: AbortSignal.timeout(60000) };
  if (message) {
    const form = new FormData();
    form.append("payload_json", JSON.stringify(message[0]));
    message[1].forEach((p, i) => form.append(`files[${i}]`, new Blob([fs.readFileSync(p)]), path.basename(p)));
    Object.assign(ask, { method: "POST", body: form });
  }
  let got, answer;
  try {
    got = await fetch(message ? `${address}?wait=true` : address, ask);
    answer = await got.json();
  } catch (e) {
    throw new Error(`Discord: ${String(e.message).split(address).join("(address)")}`);
  }
  if (!got.ok) throw new Error(`Discord: ${got.status} ${answer.message || ""}`.trim());
  return answer;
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

// What each kind of place can do: show what would go out, say who we are there, post.
const KINDS = {
  telegram: {
    show: (place, post) => telegramCalls(place, post).map(([method, fields, pictures]) => `${method} ${JSON.stringify(fields)} ${pictures.map((p) => path.basename(p)).join(", ")}`),
    look: (place, key, env) => look(env.TELEGRAM_API || "https://api.telegram.org", key, place),
    async post(place, key, env, post) {
      for (const one of telegramCalls(place, post)) await call(env.TELEGRAM_API || "https://api.telegram.org", key, one);
    },
  },
  discord: {
    show: (_, post) => discordCalls(post).map(([message, pictures]) => `${JSON.stringify(message)} ${pictures.map((p) => path.basename(p)).join(", ")}`),
    async look(_, key, env) {
      const hook = await discord(address(key, env));
      return `the webhook "${hook.name}" is there`;
    },
    async post(_, key, env, post) {
      const to = address(key, env);
      for (const one of discordCalls(post)) await discord(to, one);
    },
  },
};

/** The webhook's address, if it is one of Discord's: anything else pasted there gets nothing from us. */
function address(key, env) {
  if (DISCORD_ADDRESS.test(key)) return key;
  if (env.DISCORD_API && key.startsWith(env.DISCORD_API)) return key; // a test's own server
  throw new Error("what is saved is not the address of a Discord webhook (https://discord.com/api/webhooks/...)");
}

async function main(args, env = process.env, say = console.log) {
  const dry = args.includes("--dry");
  const only = args.includes("--only") ? args[args.indexOf("--only") + 1] : null;
  const rest = args.filter((a, i) => a !== "--dry" && a !== "--only" && (i === 0 || args[i - 1] !== "--only"));
  const asks = rest.length === 1 && rest[0] === "--check";
  const usage = 'usage: node scripts/post-news.js <folder> [--dry]   or   --text "words" [--dry]   or   --check   (and --only <id>)';
  if (rest[0] === "--text" ? rest.length !== 2 || !rest[1].trim() : rest.length !== 1) throw new Error(usage);
  const post = asks ? { text: "", pictures: [] } : rest[0] === "--text" ? check({ text: rest[1].trim(), pictures: [] }) : readPost(rest[0]);
  const file = env.NEWS_CHANNELS || path.join(__dirname, "..", "docs", "outreach", "news", "channels.json");
  const places = JSON.parse(fs.readFileSync(file, "utf8")).filter((place) => !args.includes("--only") || place.id === only);
  if (!places.length) throw new Error(`no place called "${only}" in ${path.basename(file)}`);
  let sent = 0;
  const refused = [];
  for (const place of places) {
    const kind = Object.hasOwn(KINDS, place.kind) ? KINDS[place.kind] : null;
    if (!kind) throw new Error(`${place.id}: no way to post to a "${place.kind}"`);
    if (dry && !asks) {
      for (const line of kind.show(place, post)) say(`${place.id}: ${line}`);
      continue;
    }
    const key = (env[place.token_env] || "").trim();
    if (!key) {
      say(`${place.id}: no ${place.token_env}, nothing posted there`);
      continue;
    }
    try {
      if (asks) say(`${place.id}: ${await kind.look(place, key, env)}`);
      else {
        await kind.post(place, key, env, post);
        say(`${place.id}: posted`);
        sent += 1;
      }
    } catch (e) {
      refused.push(`${place.id}: ${e.message}`);
    }
  }
  if (refused.length) throw new Error(refused.join("; "));
  return sent;
}

module.exports = { html, readPost, telegramCalls, discordCalls, main };
if (require.main === module) main(process.argv.slice(2)).catch((e) => { console.error(`post-news: ${e.message}`); process.exit(1); });
