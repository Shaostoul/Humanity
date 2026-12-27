// A SMALL WEBSOCKET CLIENT for the load test (scripts/load-test.js): thousands of frames a second
// on hundreds of sockets in one process, which node's built-in WebSocket cannot take in (it makes
// an event, a string and a copy for every frame).
//
// What it does differently: every socket of a thread reads into ONE shared buffer, and a frame is
// handed to its reader as (buffer, start, end) without a copy. The reader looks at the few bytes it
// needs. Only a frame that arrives in pieces is put together.
//
// THIS COMPUTER ONLY. `connect` opens 127.0.0.1 and takes no host name: a load test pointed at a
// live server would be an attack on it, so there is no way to say one (scripts/load-test.js, "WHY
// IT CANNOT BE AIMED"). std-only, like the rest of scripts/lib.

"use strict";

const net = require("node:net");
const tls = require("node:tls");
const crypto = require("node:crypto");

/** The one address this client opens. */
const LOOPBACK = "127.0.0.1";
/** What one thread reads at a time. Each socket's bytes are looked at before the next read. */
const READ_BYTES = 256 * 1024;

const OP_TEXT = 1;
const OP_BINARY = 2;
const OP_CLOSE = 8;
const OP_PING = 9;
const OP_PONG = 10;

/** Takes a socket's bytes in whatever pieces they come and calls `onFrame(op, buf, start, end)` once a
 *  frame. `buf` is only good during the call. */
class FrameReader {
  constructor(onFrame) {
    this.onFrame = onFrame;
    this.head = null; // a frame header cut by the end of a read (at most 14 bytes)
    this.body = null; // { op, need, got, buf } a frame whose body is still arriving
  }

  push(buf, n) {
    let at = 0;
    if (this.head) {
      // A header (or a frame so short it was kept whole) cut in two: join it with this read.
      const joined = Buffer.concat([this.head, buf.subarray(0, n)]);
      this.head = null;
      buf = joined;
      n = joined.length;
    }
    if (this.body) at = this.more(buf, 0, n);
    while (at < n) {
      const left = n - at;
      if (left < 2) return this.keepHead(buf, at, n);
      const op = buf[at] & 0x0f;
      let len = buf[at + 1] & 0x7f;
      let h = 2;
      if (len === 126) {
        if (left < 4) return this.keepHead(buf, at, n);
        len = buf.readUInt16BE(at + 2);
        h = 4;
      } else if (len === 127) {
        if (left < 10) return this.keepHead(buf, at, n);
        len = Number(buf.readBigUInt64BE(at + 2));
        h = 10;
      }
      const start = at + h;
      if (start + len <= n) {
        this.onFrame(op, buf, start, start + len);
        at = start + len;
        continue;
      }
      const whole = Buffer.allocUnsafe(len);
      buf.copy(whole, 0, start, n);
      this.body = { op, need: len, got: n - start, buf: whole };
      return;
    }
  }

  keepHead(buf, at, n) {
    this.head = Buffer.from(buf.subarray(at, n));
  }

  /** The next bytes of the frame still arriving; returns where the next frame starts. */
  more(buf, at, n) {
    const b = this.body;
    const take = Math.min(n - at, b.need - b.got);
    buf.copy(b.buf, b.got, at, at + take);
    b.got += take;
    if (b.got < b.need) return n;
    this.body = null;
    this.onFrame(b.op, b.buf, 0, b.need);
    return at + take;
  }
}

/** One client frame (masked, as RFC 6455 asks of a client). The mask is all zeros: it hides nothing
 *  on loopback, and a real one would only cost this process time. */
function clientFrame(op, payload) {
  const body = typeof payload === "string" ? Buffer.from(payload, "utf8") : payload;
  const n = body.length;
  const h = n < 126 ? 2 : n < 65536 ? 4 : 10;
  const out = Buffer.allocUnsafe(h + 4 + n);
  out[0] = 0x80 | op;
  if (h === 2) out[1] = 0x80 | n;
  else if (h === 4) {
    out[1] = 0x80 | 126;
    out.writeUInt16BE(n, 2);
  } else {
    out[1] = 0x80 | 127;
    out.writeBigUInt64BE(BigInt(n), 2);
  }
  out.fill(0, h, h + 4);
  body.copy(out, h + 4);
  return out;
}

let shared = null;

/**
 * Open a socket to the relay on this computer.
 *   port, path     the relay's port, "/ws"
 *   host           the name it says it asked for (the Host header; the connection is still to
 *                  127.0.0.1), or null for 127.0.0.1:port
 *   forwardedFor   the address it says it comes from (nginx's X-Forwarded-For)
 *   from           the address this end has, for a connection through the web server in front (TLS; it says itself where a
 *                  connection comes from, so no X-Forwarded-For then). One of this computer's own: the test sees to that.
 *   onOpen()       the relay took the upgrade
 *   onText(buf, start, end)     one text frame (see FrameReader)
 *   onBinary(buf, start, end)   one frame of bytes, the same way
 *   onBytes(n)     every read, before its frames
 *   onEnd(why)     once, however it ends
 * Returns { send(text), close(), open(), stall(), goOn() }: between the last two nothing is read, as when a phone's
 * line stops, and what the relay sends meanwhile waits where it does then: with the system, and then in the relay.
 */
function connect({ port, path = "/ws", host = null, forwardedFor = null, from = null, onOpen, onText, onBinary = () => {}, onBytes = () => {}, onEnd = () => {} }) {
  if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error(`raw-ws connects to a port on this computer, got ${JSON.stringify(port)}`);
  if (!shared) shared = Buffer.allocUnsafe(READ_BYTES);
  let upgraded = false;
  let ended = false;
  let hello = null;
  let sock = null;
  const end = (why) => {
    if (ended) return;
    ended = true;
    sock.destroy();
    onEnd(why);
  };
  const reader = new FrameReader((op, buf, start, stop) => {
    if (op === OP_TEXT) onText(buf, start, stop);
    else if (op === OP_BINARY) onBinary(buf, start, stop);
    else if (op === OP_PING) sock.write(clientFrame(OP_PONG, Buffer.from(buf.subarray(start, stop))));
    else if (op === OP_CLOSE) end("the relay closed the socket");
  });
  const take = (n, buf) => {
    if (ended) return false;
    onBytes(n);
    if (upgraded) {
      reader.push(buf, n);
      return !ended;
    }
    // The upgrade's answer, then the first frames, which may share a read.
    hello = hello ? Buffer.concat([hello, buf.subarray(0, n)]) : Buffer.from(buf.subarray(0, n));
    const stop = hello.indexOf("\r\n\r\n");
    if (stop < 0) return true;
    const status = Number(hello.subarray(9, 12).toString("latin1"));
    if (status !== 101) {
      end(`the relay answered the upgrade with ${status}: ${hello.subarray(stop + 4).toString("utf8").slice(0, 200)}`);
      return false;
    }
    upgraded = true;
    const rest = hello.subarray(stop + 4);
    hello = null;
    onOpen();
    if (rest.length) reader.push(rest, rest.length);
    return !ended;
  };
  const how = { noDelay: true, onread: { buffer: shared, callback: take } };
  // (Its certificate is one the test made for itself a minute ago.)
  sock = from ? tls.connect({ ...how, localAddress: from, servername: host, rejectUnauthorized: false, port, host: LOOPBACK }) : net.connect({ ...how, port, host: LOOPBACK });
  sock.on(from ? "secureConnect" : "connect", () => {
    sock.write(
      `GET ${path} HTTP/1.1\r\nHost: ${host || `${LOOPBACK}:${port}`}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n` +
        `Sec-WebSocket-Key: ${crypto.randomBytes(16).toString("base64")}\r\nSec-WebSocket-Version: 13\r\n` +
        (forwardedFor && !from ? `X-Forwarded-For: ${forwardedFor}\r\n` : "") +
        "\r\n",
    );
  });
  sock.on("error", (e) => end(`the connection failed: ${e.code || e.message}`));
  sock.on("end", () => end("the relay closed the connection"));
  sock.on("close", () => end("the connection closed"));
  return {
    open: () => upgraded && !ended,
    stall: () => sock.pause(),
    goOn: () => sock.resume(),
    send(text) {
      if (upgraded && !ended) sock.write(clientFrame(OP_TEXT, text));
    },
    close() {
      if (upgraded && !ended) sock.write(clientFrame(OP_CLOSE, Buffer.alloc(0)));
      end("closed here");
    },
  };
}

/** The same connection with a WebSocket's face (the part scripts/second-player.js uses): events `open`,
 *  `message` (text as a string, bytes as an ArrayBuffer), `error` and `close`, `readyState`, `send`
 *  and `close`. For a client that has to name its `Host`, which Node's own WebSocket overwrites. */
function asWebSocket(where) {
  const ws = new EventTarget();
  const say = (type, data) => ws.dispatchEvent(Object.assign(new Event(type), data));
  ws.readyState = 0;
  const line = connect({
    ...where,
    onOpen: () => ((ws.readyState = 1), say("open", {})),
    onText: (buf, start, end) => say("message", { data: buf.toString("utf8", start, end) }),
    onBinary: (buf, start, end) => say("message", { data: new Uint8Array(buf.subarray(start, end)).slice().buffer }),
    onEnd: (why) => {
      const before = ws.readyState;
      ws.readyState = 3;
      if (before === 0) say("error", { message: why });
      say("close", { reason: why });
    },
  });
  ws.send = (text) => line.send(text);
  ws.close = () => line.close();
  return ws;
}

module.exports = { LOOPBACK, FrameReader, clientFrame, connect, asWebSocket };
