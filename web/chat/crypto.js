/**
 * Humanity Network, client-side identity cryptography (inlined).
 * Uses Web Crypto API. The identity's 32-byte seed is persisted in IndexedDB, inside an Ed25519
 * CryptoKey used purely as its storage container (see SEED-ONLY IDENTITY below): every key is
 * derived from the seed under its own label, the wallet's included (web/shared/wallet.js).
 */
const DB_NAME = 'humanity-keys';
const DB_VERSION = 1;
const STORE_NAME = 'identity';
const KEY_ID = 'primary';

function openKeyDB() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB_NAME, DB_VERSION);
    req.onupgradeneeded = () => { req.result.createObjectStore(STORE_NAME, { keyPath: 'id' }); };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function storeKeypair(db, publicKeyHex, keypair) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE_NAME, 'readwrite');
    tx.objectStore(STORE_NAME).put({ id: KEY_ID, publicKeyHex, privateKey: keypair.privateKey, publicKey: keypair.publicKey });
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
  });
}

async function loadKeypair(db) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE_NAME, 'readonly');
    const req = tx.objectStore(STORE_NAME).get(KEY_ID);
    req.onsuccess = () => resolve(req.result || null);
    req.onerror = () => reject(req.error);
  });
}

function bufToHex(buf) {
  return Array.from(new Uint8Array(buf)).map(b => b.toString(16).padStart(2, '0')).join('');
}

function hexToBuf(hex) {
  const bytes = new Uint8Array(hex.length / 2);
  for (let i = 0; i < hex.length; i += 2) bytes[i / 2] = parseInt(hex.substr(i, 2), 16);
  return bytes;
}

let _ed25519Support = null;
async function supportsEd25519() {
  if (_ed25519Support === null) {
    try { await crypto.subtle.generateKey('Ed25519', true, ['sign', 'verify']); _ed25519Support = true; } catch (e) { _ed25519Support = false; }
  }
  return _ed25519Support;
}

async function generateKeypair() {
  const keypair = await crypto.subtle.generateKey('Ed25519', true, ['sign', 'verify']);
  const rawPub = await crypto.subtle.exportKey('raw', keypair.publicKey);
  return { publicKeyHex: bufToHex(rawPub), privateKey: keypair.privateKey, publicKey: keypair.publicKey, isNew: true };
}

async function requestPersistentStorage() {
  let granted = false;
  try {
    if (navigator.storage && navigator.storage.persist) {
      granted = await navigator.storage.persist();
      console.log('Persistent storage:', granted ? 'granted' : 'denied');
    }
  } catch (e) { console.warn('Persistent storage request failed:', e); }
  // A browser that did not promise to keep this site's data (or cannot be asked) is said on the
  // chat page, in plain words, with what to do (chat-storage-card.js, gap C11 (b) of
  // docs/design/mobile-pilot.md). Other pages that load this file have no card.
  if (typeof window !== 'undefined' && window.HosStorageCard) window.HosStorageCard.show(granted);
  return granted;
}

/** Save key backup to localStorage as redundancy (IndexedDB can be evicted). */
async function saveKeyBackupToLocalStorage(publicKeyHex, privateKey) {
  try {
    if (!privateKey) return;
    const exported = await crypto.subtle.exportKey('pkcs8', privateKey);
    const b64 = btoa(String.fromCharCode(...new Uint8Array(exported)));
    localStorage.setItem('humanity_key_backup', JSON.stringify({ publicKeyHex, privateKeyPkcs8: b64 }));
    console.log('Key backup saved to localStorage');
  } catch (e) { console.warn('Key backup to localStorage failed:', e); }
}

/** Try to restore key from localStorage backup. */
async function restoreKeyFromLocalStorage() {
  try {
    const raw = localStorage.getItem('humanity_key_backup');
    if (!raw) return null;
    const parsed = JSON.parse(raw);
    const privateKeyPkcs8 = parsed.privateKeyPkcs8;
    if (!privateKeyPkcs8) return null;
    const pkcs8Buf = Uint8Array.from(atob(privateKeyPkcs8), c => c.charCodeAt(0));
    // A backup the SEED-ONLY path wrote (a browser that had no Ed25519 then)
    // carries no public key; derive it, so the identity survives the update.
    const k = parsed.publicKeyHex
      ? { privateKey: await crypto.subtle.importKey('pkcs8', pkcs8Buf, 'Ed25519', true, ['sign']),
          publicKey: await crypto.subtle.importKey('raw', hexToBuf(parsed.publicKeyHex), 'Ed25519', true, ['verify']),
          publicKeyHex: parsed.publicKeyHex }
      : await ed25519FromSeed(pkcs8Buf.slice(16, 48));
    const { publicKeyHex, privateKey, publicKey } = k;
    console.log('Restored identity from localStorage backup:', publicKeyHex.substring(0, 16) + '…');
    // Re-save to IndexedDB
    try {
      const db = await openKeyDB();
      await storeKeypair(db, publicKeyHex, { privateKey, publicKey });
      console.log('Re-saved restored key to IndexedDB');
    } catch (e) { console.warn('Could not re-save to IndexedDB:', e); }
    return { publicKeyHex, privateKey, publicKey, canSign: true, isNew: false, restored: true };
  } catch (e) { console.warn('localStorage key restore failed:', e); return null; }
}

/**
 * A passphrase-protected identity in this browser, asked for until it opens, or until the person
 * chooses, after being told what it costs, to make a new one instead (the web twin of BUG-213,
 * 2026-10-24). A cancelled prompt or a wrong passphrase used to make and save a new identity by
 * itself, after which the protected one was never asked for again: on a browser without Ed25519
 * that was any visit. `open(passphrase)` returns the identity (or seed), or throws.
 * @returns {Promise<any|null>} what `open` returned, or null when the person chose a new identity.
 */
async function unlockProtectedIdentity(open) {
  const words = (key) => (window.i18n ? window.i18n.t(key) : key);
  for (;;) {
    const pp = window.prompt(words('chat.identity_locked_prompt'));
    if (pp) {
      try {
        const got = await open(pp);
        if (got) return got;
      } catch (e) {
        window.alert(words('chat.identity_not_unlocked') + '\n' + e.message);
        continue;
      }
    }
    // OK, the default, asks again; only Cancel, after these words, makes a new identity.
    if (!window.confirm(words('chat.identity_locked_choice'))) return null;
  }
}

async function getOrCreateIdentity() {
  const hasEd25519 = await supportsEd25519();
  if (!hasEd25519) {
    console.warn('This browser has no Ed25519 in WebCrypto: holding the identity seed directly');
    return seedOnlyFromStorage();
  }
  try {
    const db = await openKeyDB();
    const stored = await loadKeypair(db);
    if (stored && stored.privateKey && stored.publicKeyHex) {
      console.log('Loaded existing identity:', stored.publicKeyHex.substring(0, 16) + '…');
      // Ensure localStorage backup exists
      saveKeyBackupToLocalStorage(stored.publicKeyHex, stored.privateKey);
      return { publicKeyHex: stored.publicKeyHex, privateKey: stored.privateKey, publicKey: stored.publicKey, canSign: true, isNew: false };
    }
    // IndexedDB empty, try localStorage backup before generating new key
    const restored = await restoreKeyFromLocalStorage();
    if (restored) return restored;
    // No plaintext backup, check for passphrase-wrapped key
    if (isKeyWrapped()) {
      const wrapped = await unlockProtectedIdentity((pp) => loadWrappedKey(pp));
      if (wrapped) {
        const db2 = await openKeyDB();
        await storeKeypair(db2, wrapped.publicKeyHex, wrapped);
        await saveKeyBackupToLocalStorage(wrapped.publicKeyHex, wrapped.privateKey);
        console.log('Unlocked identity from wrapped key:', wrapped.publicKeyHex.substring(0, 16) + '…');
        return wrapped;
      }
    }
    // Generate new identity
    const kp = await generateKeypair();
    await storeKeypair(db, kp.publicKeyHex, kp);
    // Request persistent storage for new identities
    await requestPersistentStorage();
    // Save backup to localStorage
    await saveKeyBackupToLocalStorage(kp.publicKeyHex, kp.privateKey);
    console.log('Generated new identity:', kp.publicKeyHex.substring(0, 16) + '…');
    return { publicKeyHex: kp.publicKeyHex, privateKey: kp.privateKey, publicKey: kp.publicKey, canSign: true, isNew: true };
  } catch (e) {
    console.error('Identity setup failed:', e);
    // Try localStorage backup as last resort
    const restored = await restoreKeyFromLocalStorage();
    if (restored) return restored;
    // IndexedDB and the Ed25519 restore both failed: the seed still works.
    return seedOnlyFromStorage();
  }
}

async function signMessage(privateKey, content, timestamp) {
  if (!privateKey) return null;
  try {
    const payload = `${content}\n${timestamp}`;
    const sig = await crypto.subtle.sign('Ed25519', privateKey, new TextEncoder().encode(payload));
    return bufToHex(sig);
  } catch (e) { console.error('Signing failed:', e); return null; }
}

async function verifyMessage(publicKeyHex, signatureHex, content, timestamp) {
  try {
    const pubKey = await crypto.subtle.importKey('raw', hexToBuf(publicKeyHex), 'Ed25519', true, ['verify']);
    const payload = `${content}\n${timestamp}`;
    return await crypto.subtle.verify('Ed25519', pubKey, hexToBuf(signatureHex), new TextEncoder().encode(payload));
  } catch (e) { console.error('Verification failed:', e); return false; }
}

// ── The Solana wallet key ──
// Removed 2026-11-19: extractSolanaKeypair exported THIS identity key's private half (the seed
// itself) as the Solana keypair, so a wallet key handed to any wallet tool handed over the whole
// identity and every past private message (docs/reference/research/2026-11-16-pqc-review/). The
// wallet's key is now derived from the seed under its own label: web/shared/wallet.js
// walletKeyFromSeed, and exportSolanaKeypair for the 64-byte form wallet tools import.

// ── Identity Export/Import ──

/** Extract the 32-byte Ed25519 seed from a PKCS8 export. */
function extractSeedFromPkcs8(pkcs8Buf) {
  // PKCS8 for Ed25519: 48 bytes total. The 32-byte seed starts at offset 16.
  const bytes = new Uint8Array(pkcs8Buf);
  if (bytes.length === 48) {
    return bytes.slice(16, 48);
  }
  // Fallback: try last 32 bytes
  return bytes.slice(bytes.length - 32);
}

// ── SEED-ONLY IDENTITY (2026-09-30) ──
// The identity IS the 32-byte seed: Dilithium3 and Kyber768 derive from it
// (pq.js), and so, since 2026-11-19, does the Solana wallet's Ed25519 key, under
// its own label (web/shared/wallet.js walletKeyFromSeed). The Ed25519 CryptoKey
// here is only the seed's storage container: its public half is not the wallet
// address and has no other role. WebCrypto Ed25519 is recent (on by default from Chrome 137, 2025),
// so on the many phones running an older Chrome or a Chromium browser built on
// one, the old fallback made a key with no private half and attachPqIdentity
// refused to connect: "Post-quantum identity could not be initialized" (a
// report from a user in Nigeria, 2026-09-30). There the seed is held directly.
// It is saved in the SAME backup the Ed25519 path reads (humanity_key_backup,
// PKCS8), so a browser that later gains Ed25519 restores the same seed and the
// person keeps the same identity. Lost without Ed25519: the Solana wallet only
// (WebCrypto makes its key; chat signing is Dilithium3 since the PQ cutover).
const ED25519_PKCS8_PREFIX = new Uint8Array([
  0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06,
  0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20
]);

/** The standard 48-byte Ed25519 PKCS8 around a 32-byte seed (what WebCrypto exports). */
function pkcs8FromSeed(seed) {
  const p = new Uint8Array(48);
  p.set(ED25519_PKCS8_PREFIX, 0);
  p.set(seed, 16);
  return p;
}

/** An identity that holds its seed rather than an Ed25519 CryptoKey. */
function seedOnlyIdentity(seed, extra) {
  return Object.assign({ publicKeyHex: '', privateKey: null, publicKey: null, seed32: seed,
    canSign: true, seedOnly: true }, extra || {});
}

/** Save the seed as the standard localStorage backup (no public key: see restoreKeyFromLocalStorage). */
function saveSeedBackup(seed) {
  try {
    const b64 = btoa(String.fromCharCode(...pkcs8FromSeed(seed)));
    localStorage.setItem('humanity_key_backup', JSON.stringify({ publicKeyHex: '', privateKeyPkcs8: b64 }));
  } catch (e) { console.warn('Seed backup to localStorage failed:', e); }
}

/** The seed in the localStorage backup, read without WebCrypto; null if none. */
function loadSeedBackup() {
  try {
    const raw = localStorage.getItem('humanity_key_backup');
    if (!raw) return null;
    const b = JSON.parse(raw);
    if (!b.privateKeyPkcs8) return null;
    const bytes = Uint8Array.from(atob(b.privateKeyPkcs8), c => c.charCodeAt(0));
    return bytes.length === 48 ? bytes.slice(16, 48) : null;
  } catch (e) { return null; }
}

/** The seed-only identity from storage: the backup's seed, the passphrase-wrapped one, or a new one. */
async function seedOnlyFromStorage() {
  let seed = loadSeedBackup();
  if (!seed && isKeyWrapped()) {
    seed = await unlockProtectedIdentity((pp) => loadWrappedSeed(pp));
  }
  const isNew = !seed;
  if (!seed) {
    seed = crypto.getRandomValues(new Uint8Array(32));
    await requestPersistentStorage();
  }
  saveSeedBackup(seed);
  return seedOnlyIdentity(seed, { isNew });
}

/** An Ed25519 keypair from a seed, with the public key worked out through JWK. */
async function ed25519FromSeed(seed) {
  const privateKey = await crypto.subtle.importKey('pkcs8', pkcs8FromSeed(seed), 'Ed25519', true, ['sign']);
  const jwk = await crypto.subtle.exportKey('jwk', privateKey);
  if (!jwk.x) throw new Error('JWK missing public key field');
  const pubBytes = Uint8Array.from(atob(jwk.x.replace(/-/g, '+').replace(/_/g, '/')), c => c.charCodeAt(0));
  const publicKey = await crypto.subtle.importKey('raw', pubBytes, 'Ed25519', true, ['verify']);
  return { privateKey, publicKey, publicKeyHex: bufToHex(pubBytes) };
}

/** The identity's 32-byte seed, from whichever it holds; null without one. */
async function identitySeed() {
  if (!myIdentity) return null;
  if (myIdentity.seed32) return myIdentity.seed32;
  if (!myIdentity.privateKey) return null;
  return extractSeedFromPkcs8(await crypto.subtle.exportKey('pkcs8', myIdentity.privateKey));
}

/** Export the current identity as a JSON backup object. Returns null if non-extractable. */
async function exportIdentityJSON(name) {
  try {
    const seed = await identitySeed();
    if (!seed) return null;
    const exportData = {
      name: name || myName,
      publicKey: myIdentity.publicKeyHex,
      privateKey: bufToHex(seed),
      exportedAt: new Date().toISOString(),
      note: "Keep this file safe. Anyone with it can impersonate you."
    };
    // Full-PQ: the BIP39 seed (privateKey above) is the SOLE backup -
    // it deterministically re-derives Dilithium3 (identity+signing) and
    // Kyber768 (DM). No separate DM key is exported or needed anymore.
    return exportData;
  } catch (e) {
    console.error('Export failed (key may be non-extractable):', e);
    return null;
  }
}

/** Download identity as a JSON file. */
function openDevicePanel() {
  document.getElementById('device-panel-overlay').classList.add('open');
  requestDeviceList();
}

function requestDeviceList() {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'device_list_request' }));
  }
}

function renderDeviceList(devices) {
  const container = document.getElementById('device-list');
  if (!container) return;
  container.innerHTML = '';
  devices.forEach(d => {
    const div = document.createElement('div');
    div.style.cssText = 'padding:var(--space-xl);margin-bottom:var(--space-md);background:var(--bg-secondary);border-radius:var(--radius);border:1px solid var(--border);';
    const keyShort = d.public_key.substring(0, 16) + '…';
    const statusDot = d.is_online ? '🟢' : '⚫';
    const currentBadge = d.is_current ? ' <span style="color:var(--accent);font-size:0.7rem">(this device)</span>' : '';
    const date = new Date(d.registered_at).toLocaleDateString();
    div.innerHTML = `
      <div style="display:flex;align-items:center;gap:var(--space-md);margin-bottom:var(--space-sm)">
        <span>${statusDot}</span>
        <code style="font-size:0.75rem;color:var(--text-muted)">${keyShort}</code>
        ${currentBadge}
      </div>
      <div style="display:flex;align-items:center;gap:var(--space-sm);margin-bottom:var(--space-sm)">
        <input type="text" value="${(d.label || '').replace(/"/g, '&quot;')}"
               placeholder="Label (e.g. PC, Phone, Laptop)"
               maxlength="32"
               style="flex:1;font-size:0.8rem;padding:var(--space-xs) var(--space-md);background:var(--bg);border:1px solid var(--border);border-radius:var(--radius-sm);color:var(--text)"
               ${hosOn.attr('change', `labelDevice(${hosArg(d.public_key)}, this.value)`)}>
        ${!d.is_current ? `<button ${hosOn.attr('click', `revokeDevice(${hosArg(d.public_key.substring(0, 8))})`)}
                style="font-size:0.75rem;padding:var(--space-xs) var(--space-xl);background:var(--danger);border:none;border-radius:var(--radius-sm);color:#fff;cursor:pointer"
                title="Remove this device">✕</button>` : ''}
      </div>
      <div style="font-size:0.7rem;color:var(--text-muted)">Registered: ${date}</div>
    `;
    container.appendChild(div);
  });
}

/**
 * Show a QR code + copyable JSON so the user can transfer their identity
 * to a new device by scanning or pasting. The JSON is the same format
 * used by downloadIdentityBackup() / importIdentityBackup().
 */
async function openLinkDeviceModal() {
  const name = (typeof myName !== 'undefined' && myName) || localStorage.getItem('humanity_name') || 'user';
  const data = await exportIdentityJSON(name);
  if (!data) {
    alert('Cannot export identity, this key was created before backup support was added. Please download a backup from the 🔐 Backup button instead.');
    return;
  }
  const json = JSON.stringify(data, null, 2);
  // The QR encodes a fragment URL, NOT raw JSON: a phone's system camera then
  // NAVIGATES to the chat page (which reads the fragment + imports) instead of
  // handing the raw text to a browser that runs it as a web search -- which
  // leaked a user's seed to a search engine on 2026-07-12. The fragment is never
  // sent to any server. base64url so it survives in a URL.
  const b64 = btoa(JSON.stringify(data)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  const linkUrl = location.origin + '/chat/index.html#devicelink=' + b64;
  const overlay = document.createElement('div');
  overlay.id = 'link-device-overlay';
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.85);z-index:calc(var(--z-shade) + 1);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);';
  overlay.innerHTML = `
    <div style="background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius-lg);padding:var(--space-2xl);width:100%;max-width:440px;font-family:'Segoe UI',system-ui,sans-serif;color:var(--text);max-height:90vh;overflow-y:auto;">
      <h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin-bottom:var(--space-md)">📱 Link New Device</h2>
      <p style="font-size:.75rem;color:var(--accent);background:rgba(240,165,0,.08);border:1px solid rgba(240,165,0,.2);border-radius:var(--radius);padding:var(--space-xl) var(--space-lg);margin-bottom:var(--space-xl);line-height:1.55">
        ⚠️ <strong>Private:</strong> this QR code contains your private key. Only scan it in a physically private location. Close this modal immediately after use.
      </p>
      <!-- The QR and its text carry the account: covered until Show the code (/shared/phrase-cover.js). -->
      <div id="link-device-cover" style="margin-bottom:var(--space-lg)"></div>
      <div style="display:flex;gap:var(--space-xl);justify-content:flex-end">
        <button id="link-device-copy"
          style="background:var(--bg-input);border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-md) var(--space-xl);font-size:.82rem;cursor:pointer;">📋 Copy JSON</button>
        <button ${hosOn.attr('click', `hosOn.byId('link-device-overlay').remove()`)}
          style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-md) var(--space-xl);font-size:.82rem;cursor:pointer;">Close</button>
      </div>
    </div>`;
  document.body.appendChild(overlay);
  overlay.addEventListener('click', e => { if (e.target === overlay) overlay.remove(); });
  // Copy works covered or not: copying shows nothing on screen.
  const copyBtn = overlay.querySelector('#link-device-copy');
  copyBtn.addEventListener('click', () => navigator.clipboard.writeText(json).then(() => { copyBtn.textContent = 'Copied!'; }));
  // The code, covered until Show the code (2026-10-16): a QR on a livestream can be scanned from
  // the recording. Without the cover script nothing of it is drawn.
  const host = overlay.querySelector('#link-device-cover');
  if (window.HosPhraseCover) window.HosPhraseCover.code(host, (body) => drawLinkDeviceCode(body, json, linkUrl));
}

/** The device-link QR and its text, into `body` (shown only through the cover above). */
function drawLinkDeviceCode(body, json, linkUrl) {
  body.innerHTML = `
      <canvas id="link-device-qr" style="display:block;margin:0 auto var(--space-lg);border-radius:var(--radius);background:#fff;padding:6px;max-width:220px;width:100%;height:auto;"></canvas>
      <p style="font-size:.72rem;color:var(--text-muted);text-align:center;margin-bottom:var(--space-lg)">Scan with your new device's camera. Or copy the JSON below.</p>
      <textarea id="link-device-json" readonly rows="5"
        style="width:100%;background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-xl);font-size:.7rem;color:var(--text-muted);font-family:monospace;resize:none;margin-bottom:var(--space-sm)">${json.replace(/</g,'&lt;')}</textarea>`;
  // Render QR code using the shared qrcode.js helper from chat-p2p.js.
  // Falls back to text if qrcode.js isn't available (e.g. pages other than /chat).
  if (typeof renderQrCode === 'function') {
    renderQrCode('link-device-qr', linkUrl);
  } else if (typeof qrcode !== 'undefined') {
    try {
      const qr = qrcode(0, 'L');
      qr.addData(linkUrl);
      qr.make();
      const canvas = document.getElementById('link-device-qr');
      const size = Math.min(canvas.parentElement.offsetWidth - 50, 220);
      canvas.width = canvas.height = size;
      const ctx = canvas.getContext('2d');
      const cells = qr.getModuleCount();
      const cell = size / cells;
      for (let r = 0; r < cells; r++) {
        for (let c = 0; c < cells; c++) {
          ctx.fillStyle = qr.isDark(r, c) ? '#000' : '#fff';
          ctx.fillRect(c * cell, r * cell, cell, cell);
        }
      }
    } catch (e) {
      document.getElementById('link-device-qr').style.display = 'none';
    }
  } else {
    document.getElementById('link-device-qr').style.display = 'none';
  }
}

async function labelDevice(publicKey, label) {
  // Never my recovery phrase (step F, chat-warnings.js).
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(label, 'The device name was not saved.')) return;
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'device_label', public_key: publicKey, label: label }));
  }
}

async function revokeDevice(keyPrefix) {
  if (!await holdConfirm('Revoke this device? It will be disconnected and removed from your account.', { seconds: 3 })) return;
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'device_revoke', key_prefix: keyPrefix }));
  }
}

async function downloadIdentityBackup(name) {
  const data = await exportIdentityJSON(name);
  if (!data) {
    addSystemMessage("⚠️ This key was created before backup support. Register a new name to get an exportable identity.");
    return false;
  }
  const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `humanity-identity-${data.name}.json`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
  return true;
}

/** Import an identity from a JSON backup file. Returns { publicKeyHex, privateKey, publicKey, name } or throws. */
async function importIdentityFromJSON(jsonData) {
  // Validate required fields
  if (!jsonData.privateKey || !jsonData.name) {
    throw new Error("Invalid backup file: missing required fields (name, privateKey).");
  }
  if (jsonData.privateKey.length !== 64) {
    throw new Error("Invalid backup file: the private key must be a 64-character hex string.");
  }

  // Reconstruct the Ed25519 keypair from the seed
  const seedBytes = hexToBuf(jsonData.privateKey);
  // No Ed25519 here, or a backup from a seed-only browser (no public key):
  // the seed is the whole identity.
  if (!(await supportsEd25519())) {
    saveSeedBackup(seedBytes);
    localStorage.setItem('humanity_name', jsonData.name);
    return seedOnlyIdentity(seedBytes, { name: jsonData.name });
  }
  if (!jsonData.publicKey || jsonData.publicKey.length !== 64) {
    const k = await ed25519FromSeed(seedBytes);
    jsonData = Object.assign({}, jsonData, { publicKey: k.publicKeyHex });
  }

  // Build PKCS8 wrapper around the 32-byte seed
  const pkcs8Prefix = new Uint8Array([
    0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06,
    0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20
  ]);
  const pkcs8 = new Uint8Array(48);
  pkcs8.set(pkcs8Prefix, 0);
  pkcs8.set(seedBytes, 16);

  const privateKey = await crypto.subtle.importKey(
    'pkcs8', pkcs8, 'Ed25519', true, ['sign']
  );

  // Import the public key
  const pubBytes = hexToBuf(jsonData.publicKey);
  const publicKey = await crypto.subtle.importKey(
    'raw', pubBytes, 'Ed25519', true, ['verify']
  );

  // Verify the imported keypair works by signing and verifying a test message
  const testMsg = new TextEncoder().encode('test');
  const testSig = await crypto.subtle.sign('Ed25519', privateKey, testMsg);
  const valid = await crypto.subtle.verify('Ed25519', publicKey, testSig, testMsg);
  if (!valid) {
    throw new Error("Key verification failed: the public and private keys don't match.");
  }

  // Store in IndexedDB
  const db = await openKeyDB();
  await storeKeypair(db, jsonData.publicKey, { privateKey, publicKey });

  // Set name in localStorage
  localStorage.setItem('humanity_name', jsonData.name);

  return {
    publicKeyHex: jsonData.publicKey,
    privateKey,
    publicKey,
    canSign: true,
    name: jsonData.name
  };
}

// ── Recovery Phrase Display (paper backup) ──
// Goal: let users write their identity key on paper in a readable format.
// Displays the 32-byte identity seed as 8 groups of 4 hex chars (like a PIN
// sheet), easy to write down, hard to misread. No word list required.

/**
 * Return the current identity seed as a formatted "paper phrase":
 * 8 groups of 4 hex chars separated by dashes.
 * Example: a1b2-c3d4-e5f6-a7b8-c9d0-e1f2-a3b4-c5d6
 * @returns {Promise<string|null>}
 */
async function getSeedPhrase() {
  try {
    const seed = await identitySeed();
    if (!seed) return null;
    const hex = bufToHex(seed);
    // Split into 8 groups of 4 hex chars
    return hex.match(/.{1,8}/g).map(g => g.match(/.{1,4}/g).join('-')).join('  ');
  } catch (e) { return null; }
}

// ── Passphrase-Encrypted Identity Backup ──
// Goal: let users protect their identity backup file with a passphrase so that
// losing the file to an attacker doesn't compromise their identity.

/**
 * Derive an AES-256-GCM key from a user passphrase + random salt using PBKDF2.
 * Uses 600,000 iterations (OWASP 2023 recommendation for SHA-256).
 * @param {string} passphrase
 * @param {Uint8Array} salt
 * @returns {Promise<CryptoKey>}
 */
async function deriveKeyFromPassphrase(passphrase, salt) {
  const enc = new TextEncoder();
  const keyMaterial = await crypto.subtle.importKey(
    'raw', enc.encode(passphrase), 'PBKDF2', false, ['deriveKey']
  );
  return crypto.subtle.deriveKey(
    { name: 'PBKDF2', salt, iterations: 600000, hash: 'SHA-256' },
    keyMaterial,
    { name: 'AES-GCM', length: 256 },
    false,
    ['encrypt', 'decrypt']
  );
}

/**
 * Export the current identity as a passphrase-encrypted JSON file download.
 * The file is safe to store in cloud drives, it's useless without the passphrase.
 * @param {string} passphrase - User-chosen passphrase to protect the backup.
 */
async function exportEncryptedIdentityBackup(passphrase) {
  const seed = await identitySeed();
  if (!seed) throw new Error('No identity loaded.');
  if (!passphrase || passphrase.length < 8) throw new Error('Passphrase must be at least 8 characters.');

  const plain = JSON.stringify({ v: 1, name: myName, publicKey: myIdentity.publicKeyHex, privateKey: bufToHex(seed) });

  const salt = crypto.getRandomValues(new Uint8Array(16));
  const iv   = crypto.getRandomValues(new Uint8Array(12));
  const wrapKey = await deriveKeyFromPassphrase(passphrase, salt);
  const ct = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, wrapKey, new TextEncoder().encode(plain));

  const bundle = {
    v: 1, encrypted: true,
    kdf: 'PBKDF2-SHA256-600k',
    cipher: 'AES-256-GCM',
    salt: bufToHex(salt),
    iv:   bufToHex(iv),
    ct:   btoa(String.fromCharCode(...new Uint8Array(ct))),
    exportedAt: new Date().toISOString(),
  };

  const blob = new Blob([JSON.stringify(bundle, null, 2)], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `humanity-backup-${(myName || 'identity').replace(/[^a-z0-9]/gi, '_')}-encrypted.json`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
  return true;
}

/**
 * Import an identity from a passphrase-encrypted backup file.
 * Handles both encrypted bundles (v1 with `encrypted: true`) and
 * plain JSON backups created by downloadIdentityBackup().
 * @param {object} parsed - Parsed JSON from the backup file.
 * @param {string} [passphrase] - Required only for encrypted backups.
 * @returns {Promise<object>} Identity object ready to use.
 */
async function importIdentityBackup(parsed, passphrase) {
  if (parsed.encrypted) {
    if (!passphrase) throw new Error('This backup is encrypted. Please enter your passphrase.');
    const salt = hexToBuf(parsed.salt);
    const iv   = hexToBuf(parsed.iv);
    const ct   = Uint8Array.from(atob(parsed.ct), c => c.charCodeAt(0));
    const wrapKey = await deriveKeyFromPassphrase(passphrase, salt);
    let plainBuf;
    try {
      plainBuf = await crypto.subtle.decrypt({ name: 'AES-GCM', iv }, wrapKey, ct);
    } catch (e) {
      throw new Error('Wrong passphrase or corrupted backup file.');
    }
    const inner = JSON.parse(new TextDecoder().decode(plainBuf));
    return importIdentityFromJSON(inner);
  }
  // Plain backup
  return importIdentityFromJSON(parsed);
}

// ══════════════════════════════════════════════════════════════════════════════
// Passphrase-Protected Key Storage (keys at rest)
// ══════════════════════════════════════════════════════════════════════════════

const WRAPPED_KEY_LS   = 'humanity_key_wrapped';

/**
 * Encrypt the current Ed25519 (BIP39 seed) private key with a
 * passphrase and persist it in localStorage as an AES-256-GCM blob.
 * Wrapped keys are safe to leave in localStorage even if DevTools are open -
 * they are useless without the passphrase.
 * @param {string} passphrase - User-chosen passphrase (≥ 8 chars)
 */
async function wrapAndStoreKey(passphrase) {
  const seed = await identitySeed();
  if (!seed) throw new Error('No identity loaded.');
  if (!passphrase || passphrase.length < 8)  throw new Error('Passphrase must be at least 8 characters.');

  // Wrap the seed, in the Ed25519 PKCS8 it has always been stored as
  const pkcs8    = pkcs8FromSeed(seed);
  const salt     = crypto.getRandomValues(new Uint8Array(16));
  const iv       = crypto.getRandomValues(new Uint8Array(12));
  const wrapKey  = await deriveKeyFromPassphrase(passphrase, salt);
  const ct       = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, wrapKey, pkcs8);
  localStorage.setItem(WRAPPED_KEY_LS, JSON.stringify({
    v: 1, publicKeyHex: myIdentity.publicKeyHex,
    salt: bufToHex(salt), iv: bufToHex(iv),
    ct: btoa(String.fromCharCode(...new Uint8Array(ct))),
    wrappedAt: new Date().toISOString(),
  }));
  // Full-PQ: only the Ed25519/BIP39 seed is wrapped. Dilithium3 + Kyber768
  // re-derive from it deterministically on unlock, nothing else to store.
  return true;
}

/**
 * Decrypt a wrapped Ed25519 keypair from localStorage.
 * Throws 'Wrong passphrase.' if the passphrase is incorrect.
 * @param {string} passphrase
 * @returns {Promise<object|null>} Identity object or null if no wrapped key exists.
 */
/** The seed inside the passphrase-wrapped key, without WebCrypto Ed25519. */
async function loadWrappedSeed(passphrase) {
  const raw = localStorage.getItem(WRAPPED_KEY_LS);
  if (!raw) return null;
  const b = JSON.parse(raw);
  const wrapKey = await deriveKeyFromPassphrase(passphrase, hexToBuf(b.salt));
  let pkcs8;
  try {
    pkcs8 = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: hexToBuf(b.iv) }, wrapKey,
      Uint8Array.from(atob(b.ct), c => c.charCodeAt(0)));
  } catch { throw new Error('Wrong passphrase.'); }
  return extractSeedFromPkcs8(pkcs8);
}

async function loadWrappedKey(passphrase) {
  const raw = localStorage.getItem(WRAPPED_KEY_LS);
  if (!raw) return null;
  const b = JSON.parse(raw);
  const wrapKey = await deriveKeyFromPassphrase(passphrase, hexToBuf(b.salt));
  let pkcs8;
  try {
    pkcs8 = await crypto.subtle.decrypt(
      { name: 'AES-GCM', iv: hexToBuf(b.iv) },
      wrapKey,
      Uint8Array.from(atob(b.ct), c => c.charCodeAt(0))
    );
  } catch { throw new Error('Wrong passphrase.'); }
  const privateKey = await crypto.subtle.importKey('pkcs8', pkcs8, 'Ed25519', true, ['sign']);
  const publicKey  = await crypto.subtle.importKey('raw', hexToBuf(b.publicKeyHex), 'Ed25519', true, ['verify']);
  // Full-PQ: no separate DM key to restore. attachPqIdentity() re-derives
  // Dilithium3 + Kyber768 from this seed after unlock.
  return { publicKeyHex: b.publicKeyHex, privateKey, publicKey, canSign: true, isNew: false };
}

/** Returns true if the identity is currently protected by a passphrase. */
function isKeyWrapped() { return !!localStorage.getItem(WRAPPED_KEY_LS); }

/**
 * Remove the plaintext localStorage backup after confirming the wrapped copy
 * exists. Call only after wrapAndStoreKey() succeeds.
 */
function removeUnwrappedKey() {
  if (!isKeyWrapped()) throw new Error('Enable key protection before removing the plain backup.');
  localStorage.removeItem('humanity_key_backup');
}

// ══════════════════════════════════════════════════════════════════════════════
// Full-PQ identity (Dilithium3 id+signing, Kyber768 DM)
// ══════════════════════════════════════════════════════════════════════════════
// Both keys derive deterministically from the SAME 32-byte BIP39 seed as
// the Ed25519 key (see pq.js), byte-identical to the relay/native
// (KAT-locked). The Ed25519 CryptoKey is kept ONLY as the seed's storage
// container; the Solana wallet's key is derived from the seed under its own
// label (web/shared/wallet.js). The legacy ECDH-P256 DM keypair has been fully removed
//, DMs are pure ML-KEM-768 (see "Full-PQ DM" below).
let myDilithiumPublicHex = null;   // hex of the 1952-byte ML-DSA-65 public key, THE chat identity (full-PQ)
let myDilithiumSecret = null;      // Uint8Array secret key (in-memory only)
// Full-PQ DM: Kyber768 (ML-KEM-768), derived from the SAME seed.
let myKyberPublicBase64 = null;    // base64 1184-byte encapsulation key (carried by my key card)
let myKyberSecret = null;          // Uint8Array decapsulation key (in-memory only)
// My key card (2026-10-22, /shared/key-card.js): my Kyber768 key signed by my
// Dilithium3 identity, sent with every identify so anyone can check the key
// they seal to is mine. {v,key,kyber,at,sig}; signed in attachPqIdentity.
let myKeyCard = null;
let mySeed32 = null;               // the 32-byte master seed (in-memory only; keys the local DM store)
let _dmStoreKeyPromise = null;     // cached CryptoKey derivation for the local DM store

/**
 * At-rest key for the LOCAL DM history store (sealed-sender cutover:
 * long-term history lives in IndexedDB, not on the relay). Derived from
 * the seed via HKDF so a copied IndexedDB is unreadable without it —
 * this genuinely protects wrapped-key users, whose seed never sits in
 * localStorage. Non-extractable AES-GCM CryptoKey; null until identity
 * is ready.
 */
function getDmStoreKey() {
  if (!mySeed32) return null;
  if (!_dmStoreKeyPromise) {
    _dmStoreKeyPromise = (async () => {
      const base = await crypto.subtle.importKey('raw', mySeed32, 'HKDF', false, ['deriveKey']);
      return crypto.subtle.deriveKey(
        { name: 'HKDF', hash: 'SHA-256', salt: new Uint8Array(0),
          info: new TextEncoder().encode('hum/dm-store-web/v1') },
        base, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
    })();
  }
  return _dmStoreKeyPromise;
}
window.getDmStoreKey = getDmStoreKey;

/**
 * FULL-PQ identity (cutover v0.262.34). From the ONE 32-byte BIP39
 * seed derive Dilithium3 (THE chat identity + signing) AND Kyber768
 * (DM). Both are byte-identical to the relay/native (KAT-locked:
 * pq_crypto.rs::{dilithium,kyber}_cross_language_kat + pq-kat.mjs).
 * The Ed25519 CryptoKey is kept ONLY as the seed's storage container, it is
 * NO LONGER the chat identity, nor the wallet (derived under its own label).
 *
 * PQ is MANDATORY now (no Ed25519 fallback). Returns true on success;
 * false means the caller MUST NOT connect (PQ unavailable). Awaited
 * before connect so `public_key` IS the Dilithium key at identify.
 */
async function attachPqIdentity() {
  try {
    const seed = await identitySeed(); // 32-byte BIP39 master seed
    if (!seed) { console.error('FULL-PQ: no identity seed'); return false; }
    if (typeof window.pqDeriveIdentity !== 'function'
        || typeof window.pqDeriveKyber !== 'function') {
      console.error('FULL-PQ: pq.js missing, cannot derive a PQ identity');
      return false;
    }
    const pq = await window.pqDeriveIdentity(seed);  // Dilithium3
    const kp = await window.pqDeriveKyber(seed);     // Kyber768
    if (!pq || !pq.dilithiumPublicHex || !kp || !kp.kyberPublicBytes) {
      console.error('FULL-PQ: identity derivation failed, refusing to connect');
      return false;
    }
    myDilithiumPublicHex = pq.dilithiumPublicHex;
    myDilithiumSecret = pq.dilithiumSecret;
    myKyberSecret = kp.kyberSecret;
    myKyberPublicBase64 = btoa(String.fromCharCode(...kp.kyberPublicBytes));
    mySeed32 = seed;             // keys the local DM history store
    _dmStoreKeyPromise = null;   // re-derive if the identity changed
    // Promote Dilithium to THE chat identity: `publicKeyHex` is now Dilithium.
    // (The storage container's Ed25519 hex used to be stashed here as the
    // wallet's; the wallet has its own derived key since 2026-11-19.)
    myIdentity.publicKeyHex = myDilithiumPublicHex;
    myIdentity.dilithiumPublicHex = myDilithiumPublicHex;
    myIdentity.kyberPublicBase64 = myKyberPublicBase64;
    // My key card: the Kyber key above, signed by the identity above.
    myKeyCard = (typeof HosKeyCard !== 'undefined')
      ? await HosKeyCard.signCard(myDilithiumPublicHex, myKyberPublicBase64, Date.now(), (bytes) => window.pqSignMessage(myDilithiumSecret, bytes))
      : null;
    if (!myKeyCard) console.error('FULL-PQ: my key card could not be signed; nobody can send me private messages until it is');
    console.log('FULL-PQ identity:', myDilithiumPublicHex.substring(0, 16)
      + '… (Dilithium3 id + Kyber768 DM)');
    return true;
  } catch (e) {
    console.error('attachPqIdentity FAILED (PQ is mandatory):', e && e.message);
    return false;
  }
}

/**
 * Full-PQ: produce the Dilithium3 signature over `content\ntimestamp`.
 * This IS the chat message signature now, the relay verifies it against
 * `public_key` (which IS the sender's Dilithium identity key). Returns
 * hex of the 3309-byte signature, or null if PQ identity isn't ready
 * (the message then ships unsigned and the relay logs it).
 */
async function pqSignChatMessage(content, timestamp) {
  try {
    if (!myDilithiumSecret || typeof window.pqSignMessage !== 'function') return null;
    // A chat text that begins with a signing domain line ("hum/request/v2" then a newline) is never
    // signed: its signature would be the bytes of a signed request, a report or a DM's inner
    // signature (2026-11-20, pq.js pqIsReservedChatText). The relay refuses such a message too.
    // A REQUEST is signed by pqSignMyRequest below, never here.
    if (typeof window.pqIsReservedChatText !== 'function' || window.pqIsReservedChatText(content)) return null;
    const payload = `${content}\n${timestamp}`; // identical to signMessage()
    const sigBytes = await window.pqSignMessage(myDilithiumSecret, new TextEncoder().encode(payload));
    if (!sigBytes) return null;
    let hex = '';
    for (let i = 0; i < sigBytes.length; i++) hex += sigBytes[i].toString(16).padStart(2, '0');
    return hex;
  } catch (e) {
    console.warn('pqSignChatMessage failed:', e && e.message);
    return null;
  }
}

/**
 * Sign a REQUEST to the relay with my identity (an account export, a channel read, a group read, a
 * files action, a push subscription): hex of the Dilithium3 signature over
 * `hum/request/v2\n{audience}\n{purpose}\n{timestamp}` (pq.js pqSignRequest, the relay's signed_request.rs).
 * Take `timestamp` from pqRequestTimestamp() so no two requests share one: the relay takes each
 * signature once. Null when my identity is not ready.
 */
async function pqSignMyRequest(purpose, timestamp) {
  try {
    if (!myDilithiumSecret || typeof window.pqSignRequest !== 'function') return null;
    const signed = await window.pqSignRequest(myDilithiumSecret, purpose, timestamp);
    return signed ? signed.sig : null;
  } catch (e) {
    console.warn('pqSignMyRequest failed:', e && e.message);
    return null;
  }
}

// ── Full-PQ DM (Kyber768 / ML-KEM-768) ──────────────────────────────────────
// Replaces the ECDH-P256 path. The recipient's Kyber keypair is
// DETERMINISTIC from their BIP39 seed (pq.js pqDeriveKyber, identical on
// web + native), so whatever a sender encapsulates is decryptable on EVERY
// device with the seed, no random per-browser key, no vault import. This is
// the root-cause fix for the cross-client "decryption failed" bug.
//
// Envelope (packed into the relay's opaque `content` string, the relay is
// zero-knowledge and never parses it):
//   { v:1, r:{ek_ct_b64,nonce_b64,ct_b64}, s:{...} }
// `r` = sealed to the RECIPIENT's Kyber pub; `s` = sealed to OUR OWN Kyber
// pub. Dual-seal is mandatory because pure ML-KEM is recipient-only, the
// sender keeps no shared secret, so without an `s` copy a sender could not
// read their own sent messages from server history on any device.
// Function NAMES/arity are kept identical to the old ECDH helpers so the
// existing DM call sites need no structural change.

/** The Kyber768 key (base64) to seal to this person, or null: ONLY a key
 *  from their key card, checked and pinned here (chat-key-cards.js; key
 *  cards, 2026-10-22), never one a server merely said. Null too while their
 *  key has changed and waits to be accepted. (Name retained for call-site
 *  compatibility, no longer ECDH.) */
function getPeerEcdhPublic(peerKey) {
  return (typeof hosKeyCards !== 'undefined') ? hosKeyCards.sealingKey(peerKey) : null;
}

// ── Sealed-sender DM v2 (2026-08-23) ────────────────────────────────────────
// The v1 dual-seal hid CONTENT but the wire + relay row still carried
// from/to in the clear, so the relay accumulated a complete DM social
// graph (the kind the 2026 Take-Two subpoena to Discord asked for). v2 moves
// the sender INSIDE the ciphertext, Dilithium-signed:
//
//   inner = { v:2, from, to, ts, text, sig }
//   sig   = Dilithium3 over "hum/dm/v2\n{from}\n{to}\n{ts}\n{text}"
//   wire  = { v:2, ek_ct_b64, nonce_b64, ct_b64 }   (single seal)
//
// One message = TWO independent envelopes deposited via `dm_put`: sealed
// to the recipient (their server mailbox) and to ourselves (our mailbox,
// so our other devices can fetch sent history). MUST stay byte-shape
// compatible with native `net::dm_pq` (build_signed_inner / seal_v2 /
// parse_verify_inner).

const DM_SIG_DOMAIN_V2 = 'hum/dm/v2';

// Reserved control-message texts (follows removal, 2026-08-24; must match
// native net::dm_pq). Acted on by clients, never rendered.
const CTL_FOLLOW = '[[hum:follow]]';
const CTL_UNFOLLOW = '[[hum:unfollow]]';
const CTL_FRIEND_CERT = '[[hum:friend-cert]]';
// A household permit (ship homes 5b, 2026-10-12): the desktop app gives a
// friend a permit to build on, and walk into, its giver's plot on this server,
// as a note whose text is this marker and then the permit's JSON (native
// net::household note_text). The website has no game, so it holds no permits:
// chat-social.js ingestDmControl swallows the note, which is never stored,
// listed, notified or turned into a contact request
// (docs/design/ship-homes-increment-5b-plan.md 3.12). Pinned to native
// CTL_PERMIT by scripts/tests/reach-web.test.js.
const CTL_PERMIT = '[[hum:permit:v1]]';
// Tasks of my own (docs/design/tasks.md, 2026-11-02): a note to myself
// carrying my tasks, [[hum:task:v1]]{"tasks":[...]}. The Tasks page reads them
// from my mailbox itself (/shared/mine-tasks.js); the chat swallows them
// (chat-social.js ingestDmControl), so one is never stored, listed or shown as
// a message. Pinned to native CTL_TASK and to /shared/mine-tasks.js by
// scripts/tests/tasks-mine-web.test.js.
const CTL_TASK = '[[hum:task:v1]]';
// My own events between my own devices (organisations rung 3b, 2026-12-14, docs/design/
// organisations.md section 8c.6): a note to myself carrying my Calendar events,
// [[hum:cal:v1]]{"events":[...]}. The Calendar page reads them from my mailbox itself
// (/shared/calendar-mine.js notesOn); the chat swallows them (chat-social.js ingestDmControl), so
// one is never stored, listed, notified or shown as a message. Pinned to native CTL_CAL and to
// /shared/calendar-mine.js by scripts/tests/calendar-notes-web.test.js.
const CTL_CAL = '[[hum:cal:v1]]';
// Synced folders (docs/design/synced-folders.md, 2026-12-10): a note to myself carrying versions
// of files in a folder the desktop app keeps the same on all my devices, or a manifest of one,
// [[hum:files:v1]]{"folder":...}. The website keeps no folders (a web page cannot keep a folder
// on the disk in step while it is closed), so the chat only swallows them (chat-social.js
// ingestDmControl): never stored, listed or shown. Pinned to native CTL_FILES by
// scripts/tests/synced-folders-web.test.js.
const CTL_FILES = '[[hum:files:v1]]';
// Organisations, rung 2 (docs/design/organisations.md, 2026-11-15): a change an organisation's
// log took, sent to each member, [[hum:org:v1]]{"hum_org":1,...}. The Organisations page reads
// these notes from my mailbox itself (/shared/org-mail.js); the chat swallows them
// (chat-social.js ingestDmControl), so one is never stored, listed or shown as a message.
// Pinned to native CTL_ORG and to /shared/org-mail.js by scripts/tests/org-mail-web.test.js.
const CTL_ORG = '[[hum:org:v1]]';
// Block's notes to myself, [[hum:block:v1]]<key> and [[hum:unblock:v1]]<key>
// (step C, 2026-10-09), are CTL_BLOCK and CTL_UNBLOCK in /shared/block.js,
// pinned to native by scripts/tests/block-web.test.js; pqBuildSelfNote below
// seals one. The note carrying the choice for each friend between my devices,
// [[hum:choice:v1]]<friend key>/<may> (10n, 2026-10-10), is CTL_CHOICE in
// /shared/friend-pass.js (with its builder and reader), sealed the same way.
// The always-allow list's note to myself, [[hum:quiet-allow:v1]]<key>/on or /off
// (notifications rung 3, 2026-11-01), is in /shared/notify-rules.js (allowNoteText, allowNoteParse),
// applied by chat-notify.js screenAllowNote and sealed the same way.

// Friendship passes v3 (v2 2026-10-09, docs/design/blocking-and-safe-mode.md
// 10b; v3 2026-11-21). The issuer gives the grantee a pass naming the address
// this page opened (pq.js `pqAudience`, never the did:hum the server claims), a
// random serial (what a withdrawal names) and what the friend may do; the relay
// takes it only when that address is one of its own names, and checks it against
// its own facts and its withdrawal list, with no friends table. The words and the
// JSON shape come from /shared/friend-pass.js (loaded first), which is pinned to
// the relay's builder by scripts/tests/friend-pass.test.js. Nothing is minted
// before the server's identify_challenge (`window.hosServerDid`, app.js) says the
// page is signed in: a changed identity voids the passes (chat-social.js).

/**
 * Mint MY pass for `granteeHex` allowing `mayWords` (default: everything but
 * calls). Returns {cert, serial, may}, or null when the identity, the server's
 * sign-in or the address this page opened is not ready.
 */
async function pqBuildFriendCert(granteeHex, mayWords) {
  const audience = window.pqAudience ? window.pqAudience() : null;
  if (!myDilithiumSecret || !myDilithiumPublicHex || !window.hosServerDid || !passAudienceOk(audience)) return null;
  if (![myDilithiumPublicHex, granteeHex].every(friendPassFieldOk)) return null;
  const may = friendPassMay(mayWords || FRIEND_PASS_DEFAULT_MAY);
  if (!may) return null;
  const serial = Array.from(crypto.getRandomValues(new Uint8Array(FRIEND_PASS_SERIAL_BYTES)))
    .map((b) => b.toString(16).padStart(2, '0')).join('');
  const preimage = friendPassPreimage(audience, myDilithiumPublicHex, granteeHex, serial, may);
  const sig = await window.pqSignMessage(myDilithiumSecret, new TextEncoder().encode(preimage));
  if (!sig) return null;
  return { cert: friendPassJson(audience, serial, may, btoa(String.fromCharCode(...sig))), serial, may };
}

/**
 * Check that `issuerHex` gave `granteeHex` this pass. Returns {aud, serial, may}
 * when it did, null otherwise. Any server address the pass names: the relay
 * that receives it is the judge of its own names. (Whether the issuer withdrew
 * it is the relay's to know; an issuer who unfollows us also tells us.)
 */
async function pqVerifyFriendCert(issuerHex, granteeHex, certJson) {
  try {
    const pass = friendPassParse(certJson);
    if (!pass || ![issuerHex, granteeHex].every(friendPassFieldOk)) return null;
    const sig = Uint8Array.from(atob(pass.sig), (c) => c.charCodeAt(0));
    const preimage = friendPassPreimage(pass.aud, issuerHex, granteeHex, pass.serial, pass.may);
    const ok = await window.pqVerifyMessage(_hexToBytes(issuerHex), new TextEncoder().encode(preimage), sig);
    return ok ? { aud: pass.aud, serial: pass.serial, may: pass.may } : null;
  } catch { return null; }
}

function _dmSigPreimage(from, to, ts, text) {
  return `${DM_SIG_DOMAIN_V2}\n${from}\n${to}\n${ts}\n${text}`;
}

// Sealed plaintext size buckets (bytes). Must match native
// net::dm_pq::DM_PAD_BUCKETS; scripts/tests/reach-web.test.js holds the two
// to each other.
const DM_PAD_BUCKETS = [256, 1024, 4096, 16384, 32768, 65536]; // 32,768 since 2026-10-12: a permit note is about 20.8 KB; 65,536 since 2026-12-09: organisation notes (D6)

// ── Contact requests ("who can reach me", step B, 2026-10-09, 10c as
// amended in review) ──────────────────────────────────────────────────────
// A person refused for messages may send one: an ordinary signed, sealed v2
// DM, deposited with `"contact_request": true`, whose text is the marker and
// {name, pass} (/shared/reach.js contactRequestText). The pass is mine for
// them with the default `may`: asking to connect is consenting to hear back,
// and their reply carries it, so my relay's gate lets the reply in. The relay
// lets the request through whatever their audience (unless it is "nobody"),
// 5 a day per sender. The self-copy tells my other devices which pass I gave.

/**
 * Build a contact request from `myNameWord` to `partnerKey`: { recipientPut,
 * selfPut, inner, serial, may }, the recipient's put flagged. Null when the
 * identity, the server's did:hum or their DM key is not ready here, or the
 * name is not a registered-name word.
 */
async function pqBuildContactRequest(partnerKey, myNameWord) {
  try {
    if (typeof contactRequestText !== 'function') return null;
    if (!getPeerEcdhPublic(partnerKey) && !(typeof hosKeyCards !== 'undefined' && await hosKeyCards.ensure(partnerKey))) return null;
    const pass = await pqBuildFriendCert(partnerKey); // the default may: no calls
    if (!pass) return null;
    const text = contactRequestText(myNameWord, pass.cert);
    if (!text) return null;
    const built = await pqBuildDmPuts(text, partnerKey, Date.now());
    if (!built) return null;
    built.recipientPut.contact_request = true;
    return { ...built, serial: pass.serial, may: pass.may };
  } catch (e) {
    console.warn('pqBuildContactRequest failed:', e && e.message);
    return null;
  }
}

function _hexToBytes(hex) {
  const out = new Uint8Array(hex.length / 2);
  for (let i = 0; i < out.length; i++) out[i] = parseInt(hex.substr(i * 2, 2), 16);
  return out;
}

/**
 * Build the two `dm_put` frames for one DM. Returns
 *   { recipientPut, selfPut, inner }   (puts are plain objects for ws.send)
 * or null when the identity / peer key isn't ready (FAIL CLOSED — there
 * is no plaintext fallback in the v2 protocol).
 *
 * With `opts.selfOnly` (a note to myself, `partnerKey` my own key) only the
 * copy sealed to me is built: recipientPut is null.
 */
async function pqBuildDmPuts(text, partnerKey, ts, opts) {
  try {
    if (typeof window.pqDmSeal !== 'function' || typeof window.pqSignMessage !== 'function') return null;
    if (!myDilithiumPublicHex || !myDilithiumSecret || !myKyberPublicBase64) return null;
    const selfOnly = !!(opts && opts.selfOnly);
    if (selfOnly && partnerKey !== myDilithiumPublicHex) return null;
    // Their key from a checked key card; when none is pinned yet, ask for
    // their card and wait for it (chat-key-cards.js ensure). Fail closed.
    let peerKyber = selfOnly ? myKyberPublicBase64 : getPeerEcdhPublic(partnerKey);
    if (!peerKyber && !selfOnly && typeof hosKeyCards !== 'undefined') peerKyber = await hosKeyCards.ensure(partnerKey);
    if (!peerKyber) return null;
    const from = myDilithiumPublicHex;
    const preimage = _dmSigPreimage(from, partnerKey, ts, text);
    const sigBytes = await window.pqSignMessage(myDilithiumSecret, new TextEncoder().encode(preimage));
    if (!sigBytes) return null;
    const sigB64 = btoa(String.fromCharCode(...sigBytes));
    const inner = { v: 2, from, to: partnerKey, ts, text, sig: sigB64 };
    // A [[hum:friend-cert]] control carries the certificate payload
    // (self-authenticating, so outside the message signature).
    if (opts && opts.ctlCert) inner.cert = opts.ctlCert;
    // Size padding (2026-08-24): round the sealed plaintext up to a
    // bucket so ciphertext length doesn't leak message length. Buckets
    // must match native (net::dm_pq::DM_PAD_BUCKETS). Measured in UTF-8
    // BYTES, as native measures (BUG-328, 2026-11-20: string length counted
    // UTF-16 code units, so non-ASCII text overshot its bucket);
    // scripts/tests/dm-padding-web.test.js holds it to native's rule.
    {
      const bare = new TextEncoder().encode(JSON.stringify(inner)).length;
      const bucket = DM_PAD_BUCKETS.find((b) => bare + 12 <= b) || (bare + 12);
      inner.pad = ' '.repeat(Math.max(0, bucket - bare - 12));
    }
    const innerJson = JSON.stringify(inner);
    const sealTo = async (kyberPubB64) => {
      const sealed = await window.pqDmSeal(kyberPubB64, innerJson);
      if (!sealed) return null;
      return JSON.stringify({ v: 2, ek_ct_b64: sealed.ek_ct_b64, nonce_b64: sealed.nonce_b64, ct_b64: sealed.ct_b64 });
    };
    if (selfOnly) {
      const envNote = await sealTo(myKyberPublicBase64);
      if (!envNote) return null;
      return { recipientPut: null, selfPut: { type: 'dm_put', to: from, content: envNote }, inner };
    }
    const envRecipient = await sealTo(peerKyber);
    const envSelf = await sealTo(myKyberPublicBase64);
    if (!envRecipient || !envSelf) return null;
    const recipientPut = { type: 'dm_put', to: partnerKey, content: envRecipient };
    // Attach the recipient's friendship certificate when we hold one
    // (follows removal 2026-08-24): certified mail rides the friend lane;
    // without it this send spends the daily knock budget.
    try {
      const cert = window.hosDmStore && hosDmStore.ready ? hosDmStore.certFor(partnerKey) : null;
      if (cert) recipientPut.friend_cert = cert;
    } catch {}
    // A voice message says so (2026-12-08), so the relay checks the recipient's voice-message
    // setting rather than their message one (the desktop app's chat.rs build_dm_puts). Read from
    // the text itself, so every path that sends a voice marker flags it. Never on the self-copy.
    if (pqFileMarkerVoiceMs(text) !== null) recipientPut.voice_message = true;
    return {
      recipientPut,
      selfPut: { type: 'dm_put', to: from, content: envSelf },
      inner,
    };
  } catch (e) {
    console.warn('pqBuildDmPuts failed:', e && e.message);
    return null;
  }
}

/**
 * Build a sealed note to myself only (Block's notes, step C, 2026-10-09): one
 * `dm_put` to my own mailbox whose inner payload is from me to me, signed and
 * padded like any DM and sealed to my own DM key, so my other devices fetch it
 * and nobody else is sent anything. Returns { put, inner }, or null when the
 * identity is not ready.
 */
async function pqBuildSelfNote(text, ts) {
  if (!myDilithiumPublicHex) return null;
  const built = await pqBuildDmPuts(text, myDilithiumPublicHex, ts || Date.now(), { selfOnly: true });
  return built ? { put: built.selfPut, inner: built.inner } : null;
}

// ── Reports the admins can check (step D, 2026-10-09) ───────────────────────
// docs/design/blocking-and-safe-mode.md 10e. The words, the evidence items and
// the frame's shape come from /shared/report.js (loaded first), which
// scripts/tests/report-web.test.js holds to the relay's pinned preimage. Here
// the report gets my key and my signature:
//   sig = Dilithium3 over "hum/report/v1\n{me}\n{target}\n{reason}\n{blake3(evidence JSON)}\n{ts}"
// in standard base64, the hash taken over the evidence array exactly as it is
// sent (ws.send(JSON.stringify(frame)) writes the same compact JSON).

/**
 * Build my signed report: {frame} for ws.send, or {error} saying why not.
 * `fields`: {target, context, reason, note, evidence}.
 */
async function pqBuildReport(fields) {
  try {
    if (typeof buildReportFrame !== 'function') return { error: 'Reporting is not loaded on this page.' };
    if (!myDilithiumPublicHex || !myDilithiumSecret
        || typeof window.pqSignMessage !== 'function' || typeof window.pqBlake3 !== 'function') {
      return { error: 'Your identity is not ready yet. Try again in a moment.' };
    }
    return await buildReportFrame({ ...fields, reporter: myDilithiumPublicHex, ts: Date.now() }, {
      blake3: (bytes) => window.pqBlake3(bytes),
      sign: (bytes) => window.pqSignMessage(myDilithiumSecret, bytes),
    });
  } catch (e) {
    console.warn('pqBuildReport failed:', e && e.message);
    return { error: 'Your report could not be built.' };
  }
}

// ── A report about a group, to the group's creator (10j, 2026-10-10) ────────
// An ordinary signed, sealed v2 DM to the creator (the server sees nothing of
// it), whose text is /shared/group-report.js's marker and JSON, deposited with
// `"group_report": true` so the creator's relay lets it through their "who can
// reach me" setting (unless it is Nobody) when we share a group they created,
// 3 a day. No self-copy goes to my own mailbox: my other devices have nothing
// to do with a report I sent, and they would only drop it.

/**
 * Build my report to a group's creator: {put, inner, text} for ws.send, or
 * {error} saying why not. `fields`: {creator, group_id, group_name, target,
 * reason, note, items}.
 */
async function pqBuildGroupReport(fields) {
  try {
    if (typeof groupReportText !== 'function') return { error: 'Reporting is not loaded on this page.' };
    const f = fields || {};
    const built = groupReportText(f);
    if (!built || !built.text) return { error: (built && built.error) || 'Your report could not be built.' };
    const creator = typeof f.creator === 'string' ? f.creator.toLowerCase() : '';
    if (!creator || (!getPeerEcdhPublic(creator) && !(typeof hosKeyCards !== 'undefined' && await hosKeyCards.ensure(creator)))) {
      const why = creator && typeof hosKeyCards !== 'undefined' ? hosKeyCards.refusalText(creator) : null;
      return { error: (why || "The group's creator has no key card here, so the report cannot be sealed for them yet.") + ' You can send it to this server\'s admins instead.' };
    }
    const dm = await pqBuildDmPuts(built.text, creator, Date.now());
    if (!dm || !dm.recipientPut) return { error: 'Your identity is not ready yet. Try again in a moment.' };
    dm.recipientPut.group_report = true;
    return { put: dm.recipientPut, inner: dm.inner, text: built.text };
  } catch (e) {
    console.warn('pqBuildGroupReport failed:', e && e.message);
    return { error: 'Your report could not be built.' };
  }
}

// ── Encrypted private attachments (2026-08-24) ──────────────────────────────
// A file shared in a DM must be as private as the message. We encrypt it with
// a fresh random AES-256-GCM key BEFORE upload; the server stores only opaque
// ciphertext at a public URL (harmless without the key), and the key + nonce +
// metadata ride INSIDE the sealed DM envelope as a [[hum:file:v1]] marker. The
// recipient decrypts the envelope, fetches the ciphertext, and decrypts it
// locally. The server never sees the key or the plaintext.

const FILE_MARKER = '[[hum:file:v1]]';

/** Encrypt file bytes with a fresh key. Returns {cipherBytes, keyB64, nonceB64}. */
async function pqEncryptFile(bytes) {
  const rawKey = crypto.getRandomValues(new Uint8Array(32));
  const key = await crypto.subtle.importKey('raw', rawKey, { name: 'AES-GCM' }, false, ['encrypt']);
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const ct = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, bytes));
  return {
    cipherBytes: ct,
    keyB64: btoa(String.fromCharCode(...rawKey)),
    nonceB64: btoa(String.fromCharCode(...iv)),
  };
}

/** Decrypt an encrypted attachment. Returns a Uint8Array or null. */
async function pqDecryptFile(cipherBytes, keyB64, nonceB64) {
  try {
    const rawKey = Uint8Array.from(atob(keyB64), (c) => c.charCodeAt(0));
    const iv = Uint8Array.from(atob(nonceB64), (c) => c.charCodeAt(0));
    const key = await crypto.subtle.importKey('raw', rawKey, { name: 'AES-GCM' }, false, ['decrypt']);
    return new Uint8Array(await crypto.subtle.decrypt({ name: 'AES-GCM', iv }, key, cipherBytes));
  } catch (e) {
    console.warn('pqDecryptFile failed (wrong key / tampered):', e && e.message);
    return null;
  }
}

/** Build the [[hum:file:v1]] marker text that rides in a sealed DM. */
function pqBuildFileMarker(meta) {
  const json = JSON.stringify(meta);
  return FILE_MARKER + btoa(unescape(encodeURIComponent(json)));
}

/** Parse a file marker back to its metadata, or null if not a file message. */
function pqParseFileMarker(text) {
  if (typeof text !== 'string' || !text.startsWith(FILE_MARKER)) return null;
  try {
    return JSON.parse(decodeURIComponent(escape(atob(text.slice(FILE_MARKER.length)))));
  } catch { return null; }
}

// ── Voice messages (2026-12-08, docs/design/voice-messages.md) ──
// A voice message is a private file like any other: one Ogg Opus file (RFC 7845), sealed and
// uploaded the same way, its marker carrying `"voice":{"ms":N}` after the file's fields, which both
// apps read as "draw a player row, not a file card" (the desktop's src/net/dm_pq.rs
// build_voice_marker and file_marker_voice_ms; both are held to
// scripts/tests/fixtures/file-marker-voice.json). Only `mime` "audio/ogg" with a whole `voice.ms`
// above zero is a voice message: anything else shows as a file card.
const VOICE_MIME = 'audio/ogg';
const VOICE_FILE_NAME = 'voice-message.opus';

/** The marker for a recorded voice message `ms` long: the file's fields in the desktop app's order, then its length. */
function pqBuildVoiceMarker(meta, ms) {
  return pqBuildFileMarker({
    url: meta.url, k: meta.k, n: meta.n, name: VOICE_FILE_NAME, mime: VOICE_MIME, size: meta.size, voice: { ms },
  });
}

/** A voice message's length in milliseconds from a file marker's fields, or null when it is not one. */
function pqFileMetaVoiceMs(meta) {
  if (!meta || typeof meta !== 'object' || meta.mime !== VOICE_MIME) return null;
  const ms = meta.voice && typeof meta.voice === 'object' ? meta.voice.ms : null;
  return Number.isSafeInteger(ms) && ms > 0 ? ms : null;
}

/** A voice message's length in milliseconds when `text` is the marker of one, else null. */
function pqFileMarkerVoiceMs(text) {
  return pqFileMetaVoiceMs(pqParseFileMarker(text));
}

window.pqEncryptFile = pqEncryptFile;
window.pqDecryptFile = pqDecryptFile;
window.pqBuildFileMarker = pqBuildFileMarker;
window.pqParseFileMarker = pqParseFileMarker;
window.pqBuildVoiceMarker = pqBuildVoiceMarker;
window.pqFileMetaVoiceMs = pqFileMetaVoiceMs;
window.pqFileMarkerVoiceMs = pqFileMarkerVoiceMs;
window.FILE_MARKER = FILE_MARKER;
window.VOICE_MIME = VOICE_MIME;
window.VOICE_FILE_NAME = VOICE_FILE_NAME;

/**
 * Open a v2 wire envelope with OUR OWN Kyber secret and VERIFY the inner
 * Dilithium signature against the claimed `from` key. Returns the inner
 * ({from,to,ts,text,sig,cert}) or null — a spoofed/tampered sender must never
 * render as that sender.
 *
 * Both parts are read by the one strict reader both apps share (BUG-517, 2026-12-13;
 * /shared/strict-json.js dmEnvelope and dmVerify, the twins of dm_pq.rs open_v2_word and
 * read_inner, held together by scripts/tests/fixtures/dm-inner-strict-v1.json): exactly the
 * fields each part has, whole numbers written as whole numbers, base64 and the keys in their one
 * spelling, nothing filled in for a field the signature covers. JSON.parse and atob read a ts
 * written 1.0 as 1 (the desktop read 0) and took respelled base64, so a DM's signature checked here
 * and not on the desktop.
 */
async function pqOpenDmEnvelope(contentStr) {
  try {
    if (typeof window.pqDmOpen !== 'function' || !myKyberSecret) return null;
    const env = HosStrictJson.dmEnvelope(contentStr);
    if (!env.ok) return null;
    const innerJson = await window.pqDmOpen(myKyberSecret, env.ek, env.nonce, env.ct);
    if (innerJson === null || innerJson === undefined) return null;
    const read = await HosStrictJson.dmVerify(innerJson, (pub, msg, sig) => window.pqVerifyMessage(pub, msg, sig));
    if (!read.ok) {
      console.warn(`DM inner part refused (${read.reason}): dropped`);
      return null;
    }
    const inner = read.inner;
    return { from: inner.from, to: inner.to, ts: inner.ts, text: inner.text, sig: inner.sig, cert: inner.cert };
  } catch (e) {
    console.warn('pqOpenDmEnvelope failed:', e && e.message);
    return null;
  }
}

/** Back-compat alias, some call sites use the explicit Kyber name. */
function getPeerKyberPublic(peerKey) { return getPeerEcdhPublic(peerKey); }

// ══════════════════════════════════════════════════════════════════════════════
// End E2EE
// ══════════════════════════════════════════════════════════════════════════════

// ══════════════════════════════════════════════════════════════════════════════
// BIP39 Recovery Phrase, 24-word paper backup for the Ed25519 identity key
// ══════════════════════════════════════════════════════════════════════════════
// Goal: let users write 24 words on paper and fully restore their identity
// on a new device with no cloud, no server, no QR code required.
//
// Encoding: 256-bit entropy (the 32-byte identity seed) + 8-bit SHA-256 checksum
//           = 264 bits → 24 × 11 bits → 24 BIP39 words.
//
// The wordlist is loaded from window.BIP39_ENGLISH (bip39-english.js must be
// loaded before crypto.js).  If unavailable the functions return null gracefully.

/** @returns {string[]|null} The 2048-word BIP39 English list, or null. */
function bip39Words() {
  return (typeof window !== 'undefined' && Array.isArray(window.BIP39_ENGLISH) &&
          window.BIP39_ENGLISH.length === 2048)
    ? window.BIP39_ENGLISH : null;
}

/**
 * Encode a 32-byte Uint8Array as a 24-word BIP39 mnemonic.
 * 256-bit entropy + 8-bit checksum → 264 bits → 24 × 11 bits.
 * @param {Uint8Array} seed32
 * @returns {Promise<string|null>} Space-separated 24 words, or null.
 */
async function mnemonicFromSeed(seed32) {
  const words = bip39Words();
  if (!words || seed32.length !== 32) return null;
  // Compute 8-bit checksum: first byte of SHA-256(seed)
  const hashBuf = await crypto.subtle.digest('SHA-256', seed32);
  const checksum = new Uint8Array(hashBuf)[0];
  // Build bit array: 256 entropy bits + 8 checksum bits = 264 bits
  const bits = [];
  for (const byte of seed32) for (let i = 7; i >= 0; i--) bits.push((byte >> i) & 1);
  for (let i = 7; i >= 0; i--) bits.push((checksum >> i) & 1);
  // Group into 24 × 11-bit chunks → word indices
  const result = [];
  for (let i = 0; i < 24; i++) {
    let idx = 0;
    for (let j = 0; j < 11; j++) idx = (idx << 1) | bits[i * 11 + j];
    result.push(words[idx]);
  }
  return result.join(' ');
}

/**
 * Decode a 24-word BIP39 mnemonic back to the 32-byte seed.
 * Validates word membership and SHA-256 checksum.
 * @param {string} mnemonic - Space-separated 24 words (case-insensitive).
 * @returns {Promise<Uint8Array>} 32-byte seed.
 * @throws {Error} If words are invalid or checksum fails.
 */
async function seedFromMnemonic(mnemonic) {
  const words = bip39Words();
  if (!words) throw new Error('BIP39 wordlist not loaded.');
  const list = mnemonic.toLowerCase().trim().split(/\s+/);
  if (list.length !== 24) throw new Error('Recovery phrase must be exactly 24 words.');
  // Decode words → bit array (264 bits)
  const bits = [];
  for (const word of list) {
    const idx = words.indexOf(word);
    if (idx < 0) throw new Error(`Unknown word: "${word}". Check spelling.`);
    for (let j = 10; j >= 0; j--) bits.push((idx >> j) & 1);
  }
  // Extract 256 entropy bits → 32 bytes
  const seed = new Uint8Array(32);
  for (let i = 0; i < 32; i++) {
    for (let j = 0; j < 8; j++) seed[i] = (seed[i] << 1) | bits[i * 8 + j];
  }
  // Verify 8-bit checksum
  const hashBuf = await crypto.subtle.digest('SHA-256', seed);
  const expectedChecksum = new Uint8Array(hashBuf)[0];
  let actualChecksum = 0;
  for (let i = 0; i < 8; i++) actualChecksum = (actualChecksum << 1) | bits[256 + i];
  if (actualChecksum !== expectedChecksum) {
    // The desktop app says the same (src/net/identity.rs PHRASE_DOES_NOT_ADD_UP, 2026-10-16).
    throw new Error('One of the words is not right: the 24 words do not add up. Check each word against your written copy, in order.');
  }
  return seed;
}

/** How many BIP39 words a HumanityOS recovery phrase has. One place, so no
 *  restore surface can quietly disagree with another. */
const MNEMONIC_WORD_COUNT = 24;

/**
 * Normalize and SHAPE-validate a typed or pasted recovery phrase.
 *
 * PURE STRING HANDLING, no crypto: this only lowercases, collapses runs of
 * whitespace, and counts the words, so every restore surface (login modal,
 * in-chat restore modal, settings page) applies the SAME rules and prints the
 * SAME message instead of hand-rolling its own copy. The authoritative check
 * is still the BIP39 checksum inside seedFromMnemonic(), which
 * restoreIdentityFromMnemonic() runs, this does not replace it and must never
 * be treated as proof the phrase is valid.
 *
 * @param {string} text - Raw textarea/input contents.
 * @returns {{mnemonic: string, wordCount: number, ok: boolean, error: string|null}}
 */
function normalizeMnemonicInput(text) {
  const mnemonic = String(text == null ? '' : text).trim().toLowerCase().replace(/\s+/g, ' ');
  const wordCount = mnemonic ? mnemonic.split(' ').filter(Boolean).length : 0;
  const ok = wordCount === MNEMONIC_WORD_COUNT;
  return {
    mnemonic,
    wordCount,
    ok,
    error: ok
      ? null
      : `Expected ${MNEMONIC_WORD_COUNT} words, got ${wordCount}. Check for extra spaces or missing words.`,
  };
}

/**
 * Return the current identity as a 24-word BIP39 mnemonic.
 * @returns {Promise<string|null>} Mnemonic string or null if unavailable.
 */
async function generateMnemonic() {
  // Try 1: the in-memory identity (its CryptoKey, or its seed on a seed-only browser)
  if (myIdentity && (myIdentity.privateKey || myIdentity.seed32)) {
    try {
      const seed = await identitySeed();
      return await mnemonicFromSeed(seed);
    } catch (e) { console.warn('generateMnemonic: in-memory export failed, trying localStorage backup'); }
  }
  // Try 2: fall back to localStorage PKCS8 backup (survives IndexedDB extractable flag loss)
  try {
    const raw = localStorage.getItem('humanity_key_backup');
    if (raw) {
      const backup = JSON.parse(raw);
      if (backup.privateKeyPkcs8) {
        const pkcs8Buf = Uint8Array.from(atob(backup.privateKeyPkcs8), c => c.charCodeAt(0));
        const seed = extractSeedFromPkcs8(pkcs8Buf.buffer);
        // Also fix the in-memory key and IndexedDB for future use
        try {
          const fixedKey = await crypto.subtle.importKey('pkcs8', pkcs8Buf, 'Ed25519', true, ['sign']);
          const pubBuf = hexToBuf(backup.publicKeyHex);
          const fixedPub = await crypto.subtle.importKey('raw', pubBuf, 'Ed25519', true, ['verify']);
          if (myIdentity) { myIdentity.privateKey = fixedKey; myIdentity.publicKey = fixedPub; }
          const db = await openKeyDB();
          await storeKeypair(db, backup.publicKeyHex, { privateKey: fixedKey, publicKey: fixedPub });
          console.log('generateMnemonic: fixed extractable key from localStorage backup');
        } catch (fixErr) { console.warn('Could not fix key in IndexedDB:', fixErr); }
        return await mnemonicFromSeed(seed);
      }
    }
  } catch (e2) { console.error('generateMnemonic: localStorage fallback also failed:', e2); }
  return null;
}

/**
 * Restore identity from a 24-word BIP39 mnemonic.
 * Derives the Ed25519 keypair, stores it to IndexedDB + localStorage,
 * and returns an identity object ready to pass to reconnect().
 * @param {string} mnemonic - 24-word recovery phrase.
 * @returns {Promise<object>} Identity: { publicKeyHex, privateKey, publicKey, canSign }
 * @throws {Error} If the mnemonic is invalid or the browser lacks Ed25519 support.
 */
async function restoreIdentityFromMnemonic(mnemonic) {
  // Decode + checksum-validate the 24 words → 32-byte seed
  const seed = await seedFromMnemonic(mnemonic);

  // Wrap in Ed25519 PKCS8 structure (same prefix used by importIdentityFromJSON)
  const pkcs8Prefix = new Uint8Array([
    0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06,
    0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20
  ]);
  const pkcs8 = new Uint8Array(48);
  pkcs8.set(pkcs8Prefix, 0);
  pkcs8.set(seed, 16);

  // No Ed25519 in this browser: the seed is the whole identity.
  if (!(await supportsEd25519())) {
    saveSeedBackup(seed);
    console.log('Identity restored from mnemonic (seed-only browser)');
    return seedOnlyIdentity(seed, { isNew: false, restored: true });
  }

  // Import private key
  const privateKey = await crypto.subtle.importKey('pkcs8', pkcs8, 'Ed25519', true, ['sign']);

  // Derive public key via JWK export (Chrome 80+/Firefox 79+: JWK includes `x` = public key)
  let publicKeyHex;
  let publicKey;
  try {
    const jwk = await crypto.subtle.exportKey('jwk', privateKey);
    if (!jwk.x) throw new Error('JWK missing public key field');
    // base64url → bytes → hex
    const pubBytes = Uint8Array.from(atob(jwk.x.replace(/-/g, '+').replace(/_/g, '/')), c => c.charCodeAt(0));
    publicKeyHex = bufToHex(pubBytes);
    publicKey = await crypto.subtle.importKey('raw', pubBytes, 'Ed25519', true, ['verify']);
  } catch (e) {
    throw new Error('Could not derive your key from the recovery phrase. Your browser may not fully support Ed25519. Error: ' + e.message);
  }

  // Sanity-check: sign + verify a test message
  const test = new TextEncoder().encode('humanity-identity-verify');
  const sig = await crypto.subtle.sign('Ed25519', privateKey, test);
  const ok  = await crypto.subtle.verify('Ed25519', publicKey, sig, test);
  if (!ok) throw new Error('Key self-verification failed: the recovery phrase may be wrong.');

  // Persist to IndexedDB and localStorage backup
  const db = await openKeyDB();
  await storeKeypair(db, publicKeyHex, { privateKey, publicKey });
  await saveKeyBackupToLocalStorage(publicKeyHex, privateKey);

  console.log('Identity restored from mnemonic:', publicKeyHex.substring(0, 16) + '…');
  return { publicKeyHex, privateKey, publicKey, canSign: true, isNew: false, restored: true };
}

/**
 * Encrypt a BIP39 mnemonic with a user passphrase and return a small portable
 * JSON blob that can be saved anywhere (file, password manager note, cloud).
 * Uses PBKDF2-SHA256 (600k iterations) → AES-256-GCM, same as identity backup.
 * The output contains everything needed to decrypt, with no server involved.
 * @param {string} mnemonic  - 24-word space-separated BIP39 phrase.
 * @param {string} passphrase - User-chosen encryption passphrase.
 * @returns {Promise<object>} Blob: { v, enc, iv, salt } (all base64).
 */
async function encryptMnemonic(mnemonic, passphrase) {
  const salt = crypto.getRandomValues(new Uint8Array(16));
  const iv   = crypto.getRandomValues(new Uint8Array(12));
  const key  = await deriveKeyFromPassphrase(passphrase, salt);
  const data = new TextEncoder().encode(mnemonic);
  const encBuf = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, data);
  const b64 = buf => btoa(String.fromCharCode(...new Uint8Array(buf)));
  return {
    v:    1,
    type: 'humanity-mnemonic',
    enc:  b64(encBuf),
    iv:   b64(iv),
    salt: b64(salt),
  };
}

/**
 * Decrypt a mnemonic blob produced by encryptMnemonic().
 * @param {object} blob       - The { v, enc, iv, salt } object.
 * @param {string} passphrase - The passphrase used when encrypting.
 * @returns {Promise<string>} The 24-word mnemonic.
 * @throws {Error} If the passphrase is wrong or the blob is malformed.
 */
async function decryptMnemonic(blob, passphrase) {
  if (!blob || blob.type !== 'humanity-mnemonic') throw new Error('Not a mnemonic backup file.');
  const b64dec = s => Uint8Array.from(atob(s), c => c.charCodeAt(0));
  const salt = b64dec(blob.salt);
  const iv   = b64dec(blob.iv);
  const enc  = b64dec(blob.enc);
  const key  = await deriveKeyFromPassphrase(passphrase, salt);
  let plain;
  try {
    plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv }, key, enc);
  } catch {
    throw new Error('Wrong passphrase or corrupted file.');
  }
  return new TextDecoder().decode(plain);
}

/**
 * Encrypt a mnemonic and trigger a browser download of a tiny JSON file the
 * user can store anywhere, cloud, USB, password manager attachment.
 * Accepts an already-generated mnemonic string, or generates one if omitted.
 * @param {string|null} mnemonic  - Pre-generated mnemonic, or null to generate.
 * @param {string}      passphrase - User-chosen passphrase.
 */
async function downloadEncryptedMnemonic(mnemonic, passphrase) {
  if (!mnemonic) mnemonic = await generateMnemonic();
  if (!mnemonic) throw new Error('Key is not extractable, use Encrypted Backup instead.');
  const blob = await encryptMnemonic(mnemonic, passphrase);
  const json = JSON.stringify(blob, null, 2);
  const a = document.createElement('a');
  a.href = 'data:application/json;charset=utf-8,' + encodeURIComponent(json);
  a.download = 'humanity-phrase-backup.json';
  a.click();
}
