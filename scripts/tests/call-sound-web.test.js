// How a call sounds is what Settings > Sound says (web/chat/chat-voice-sound.js; docs/BUGS.md, "a speaker and a loudness that
// no call used"), on the real chat page in a real browser with the browser's own false microphone:
//  1. the microphone is as loud as "How loud others hear you" says, measured: twice as loud at 200 %, half at 50 %; at 100 % it
//     is the microphone itself; and a stop lets go of the real one;
//  2. each voice in a room is as loud as its own Volume times the room's Volume times the dial for everything, and a change in
//     Settings in another tab is heard at once; a call between two follows the same dial;
//  3. the voices play on the speaker chosen, and a speaker that is gone leaves them where they are.
//
// Run: node --test scripts/tests/call-sound-web.test.js (in `just rig-tests`). HOS_WEB_DIR points it at another copy of web/.
// Seen red 2027-01-01 on a copy with a break for each: 1 the microphone always as it is ("twice as loud"), 2 a voice as loud as
// its own Volume alone (1 for 0.5), 3 no speaker asked for ([] for headphones).

"use strict";

const { test } = require("node:test");
const assert = require("node:assert");
const PW = require("../phone-web.js");
const { findBrowser } = require("../browser-webrtc.js");

const skip = findBrowser() ? false : "no Chrome or Edge on this machine";
let server, browser;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The chat page with these settings kept, its server silent; `run` runs something there. */
async function chat(settings) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp("Target.createBrowserContext", {});
  const { targetId } = await browser.cdp("Target.createTarget", { url: "about:blank", browserContextId });
  const { sessionId } = await browser.cdp("Target.attachToTarget", { targetId, flatten: true });
  await browser.cdp("Page.enable", {}, sessionId);
  const before = (s) => {
    localStorage.setItem("humanity_settings", JSON.stringify(s));
    window.WebSocket = class { addEventListener() {} removeEventListener() {} close() {} send() {} };
    // Each speaker asked for; "gone" is one that is not there any more. And a steady tone for a microphone.
    window.speakers = [];
    const sink = function (id) { window.speakers.push(id); return id === "gone" ? Promise.reject(new Error("no such speaker")) : Promise.resolve(); };
    AudioContext.prototype.setSinkId = sink;
    HTMLMediaElement.prototype.setSinkId = sink;
    window.falseMics = [];
    navigator.mediaDevices.getUserMedia = async () => {
      const ctx = new AudioContext(), tone = ctx.createOscillator(), soft = ctx.createGain(), to = ctx.createMediaStreamDestination();
      await ctx.resume();
      soft.gain.value = 0.2;
      tone.connect(soft).connect(to);
      tone.start();
      window.falseMics.push(to.stream);
      return to.stream;
    };
  };
  await browser.cdp("Page.addScriptToEvaluateOnNewDocument", { source: `(${before})(${JSON.stringify(settings)});` }, sessionId);
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  await browser.cdp("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/chat#restore` }, sessionId); // with the box for the 24 words: an empty browser is else led to the welcome
  for (let i = 0; ; i++) {
    try { if (await run(() => document.readyState === "complete" && typeof setupPeerAudio === "function")) break; } catch (e) { /* between two pages */ }
    if (i > 200) assert.fail(`the chat page never opened: ${await run(() => location.href + " " + document.readyState + " " + typeof setupPeerAudio + " " + typeof HosCallSound)}`);
    await new Promise((r) => setTimeout(r, 50));
  }
  return { run, close: () => browser.cdp("Target.disposeBrowserContext", { browserContextId }) };
}

/** In the page: how loud a stream is, the mean of its waves over a third of a second. */
async function loudness(stream) {
  const ctx = new AudioContext(), ear = ctx.createAnalyser(), wave = new Float32Array(2048);
  await ctx.resume();
  ear.fftSize = 2048;
  ctx.createMediaStreamSource(stream).connect(ear);
  await new Promise((r) => setTimeout(r, 400));
  let sum = 0;
  for (let i = 0; i < 8; i++) {
    ear.getFloatTimeDomainData(wave);
    sum += Math.sqrt(wave.reduce((s, v) => s + v * v, 0) / wave.length);
    await new Promise((r) => setTimeout(r, 40));
  }
  await ctx.close();
  return sum / 8;
}

test("1. others hear you as loud as you chose, and hanging up lets go of the microphone", { skip, timeout: 60000 }, async () => {
  const p = await chat({ "mic-gain": "200" });
  await p.run(`() => { window.loudness = ${loudness}; }`);
  const twice = await p.run(async () => {
    const sent = await HosCallSound.mic({}), real = window.falseMics[0];
    const said = [await loudness(sent), await loudness(real)];
    const set = JSON.parse(localStorage.getItem("humanity_settings"));
    localStorage.setItem("humanity_settings", JSON.stringify({ ...set, "mic-gain": "50" }));
    window.dispatchEvent(new StorageEvent("storage", { key: "humanity_settings" }));
    said.push(await loudness(sent));
    sent.getTracks().forEach((t) => t.stop());
    return [...said, real.getTracks()[0].readyState, sent !== real];
  });
  assert.ok(twice[1] > 0.05, `the tone is heard: ${twice}`);
  assert.ok(Math.abs(twice[0] / twice[1] - 2) < 0.2, `twice as loud: ${twice}`);
  assert.ok(Math.abs(twice[2] / twice[1] - 0.5) < 0.1, `then half, in the same call: ${twice}`);
  assert.deepStrictEqual(twice.slice(3), ["ended", true], "the real microphone is let go");
  const plain = await p.run(async () => {
    localStorage.setItem("humanity_settings", JSON.stringify({ "mic-gain": "100" }));
    return (await HosCallSound.mic({})) === window.falseMics[1];
  });
  assert.ok(plain, "at 100 % it is the microphone itself");
  await p.close();
});

test("2. a voice is as loud as its own Volume, the room's and the dial for everything", { skip, timeout: 60000 }, async () => {
  const p = await chat({ "speaker-vol": "50" });
  const said = await p.run(async () => {
    const at = () => Math.round(window._peerAudio.maria.gain.gain.value * 1000) / 1000;
    const stream = await navigator.mediaDevices.getUserMedia({});
    setupPeerAudio("maria", new Audio(), stream);
    const all = [at()];
    setVoiceRoomVolume("50");
    all.push(at());
    localStorage.setItem("humanity_settings", JSON.stringify({ "speaker-vol": "80" }));
    window.dispatchEvent(new StorageEvent("storage", { key: "humanity_settings" }));
    all.push(at());
    const two = document.body.appendChild(new Audio());
    HosCallSound.hear(two);
    all.push(Math.round(two.volume * 1000) / 1000);
    localStorage.setItem("humanity_settings", JSON.stringify({ "speaker-vol": "0" }));
    window.dispatchEvent(new StorageEvent("storage", { key: "humanity_settings" }));
    all.push(at(), two.volume);
    return all;
  });
  // Maria's own Volume is 100: the dial at 50; the room at half of that; the dial at 80 beside the room's half. A call
  // between two has no room: the dial alone. Then the dial at nothing.
  assert.deepStrictEqual(said, [0.5, 0.25, 0.4, 0.8, 0, 0]);
  await p.close();
});

test("3. the voices play on the speaker chosen, and stay where they are when it is gone", { skip, timeout: 60000 }, async () => {
  const p = await chat({ "speaker-device": "headphones" });
  const said = await p.run(async () => {
    setupPeerAudio("maria", new Audio(), await navigator.mediaDevices.getUserMedia({}));
    const first = [...new Set(window.speakers)];
    localStorage.setItem("humanity_settings", JSON.stringify({ "speaker-device": "gone" }));
    window.dispatchEvent(new StorageEvent("storage", { key: "humanity_settings" }));
    await new Promise((r) => setTimeout(r, 50));
    return [first, window.speakers[window.speakers.length - 1], window._peerAudio.maria.gain.gain.value];
  });
  assert.deepStrictEqual(said, [["headphones"], "gone", 1]);
  await p.close();
});
