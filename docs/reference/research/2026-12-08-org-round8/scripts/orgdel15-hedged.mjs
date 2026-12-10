// orgdel15: does the website's production signer (web/chat/pq.js:100, m.ml_dsa65.sign(messageBytes, secretKey),
// no options) sign deterministically? Two signatures of one message with one key, compared.
import * as m from 'file:///C:/Humanity/web/shared/vendor/noble-pq.bundle.js';
const kp = m.ml_dsa65.keygen(new Uint8Array(32).fill(7));
const msg = new TextEncoder().encode('a turn');
const a = m.ml_dsa65.sign(msg, kp.secretKey), b = m.ml_dsa65.sign(msg, kp.secretKey);
const c = m.ml_dsa65.sign(msg, kp.secretKey, { extraEntropy: false }), d = m.ml_dsa65.sign(msg, kp.secretKey, { extraEntropy: false });
console.log('as pq.js calls it, two signatures equal:', Buffer.compare(Buffer.from(a), Buffer.from(b)) === 0);
console.log('with extraEntropy: false, two signatures equal:', Buffer.compare(Buffer.from(c), Buffer.from(d)) === 0);
