// Certificates renew through the RUNNING nginx (2026-12-17). Until then scripts/provision-vps.sh
// installed renewal hooks that stopped nginx before every certbot attempt and started it after, for
// the main certificate's --standalone renewal. Once any certificate on the box was due, that took
// the whole site down for seconds twice a day, and the webroot certificate beside it
// (git.united-humanity.us) could never renew: Let's Encrypt's check hit a stopped nginx,
// "Connection refused", ten days before it expired. Now every certificate renews by --webroot,
// answered from /var/www/letsencrypt by nginx's port-80 servers, and a deploy hook reloads nginx.
//
// Seen red against the scripts as they were (git show HEAD~ of this change): "the provisioning
// script still writes a renewal hook that stops nginx".

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");

const ROOT = process.env.HOS_ROOT || path.resolve(__dirname, "..", "..");
const read = (p) => fs.readFileSync(path.join(ROOT, p), "utf8").replace(/\r\n/g, "\n");
const WEBROOT = "/var/www/letsencrypt";

/** The `server { ... }` blocks of an nginx file that listen on port 80, as text. */
function port80Servers(conf) {
  const out = [];
  const re = /^server\s*\{/gm;
  let m;
  while ((m = re.exec(conf))) {
    let depth = 0;
    let i = m.index + m[0].length - 1;
    for (; i < conf.length; i++) {
      if (conf[i] === "{") depth++;
      else if (conf[i] === "}" && --depth === 0) break;
    }
    const block = conf.slice(m.index, i + 1);
    if (/^\s*listen\s+(\[::\]:)?80\b/m.test(block)) out.push(block);
  }
  return out;
}

test("the provisioning script never stops nginx for a renewal, and reloads it after one", () => {
  const sh = read("scripts/provision-vps.sh");
  assert.ok(!/>\s*\/etc\/letsencrypt\/renewal-hooks\/pre\/stop-nginx\.sh/.test(sh), "the provisioning script still writes a renewal hook that stops nginx");
  assert.ok(/rm -f \/etc\/letsencrypt\/renewal-hooks\/pre\/stop-nginx\.sh/.test(sh), "a server provisioned before 2026-12-17 keeps its stop-nginx hook (the script must remove it)");
  assert.ok(/>\s*\/etc\/letsencrypt\/renewal-hooks\/deploy\/reload-nginx\.sh/.test(sh), "nothing reloads nginx after a renewal, so it would serve the old certificate");
  assert.ok(sh.includes(`certbot reconfigure --cert-name "$DOMAIN" --webroot --webroot-path ${WEBROOT}`), "the main certificate is not switched to renew by webroot");
  // The switch must come after nginx is up (reconfigure runs a dry run through it) and after the
  // --expand, which writes standalone back into the renewal file.
  const at = (s) => sh.indexOf(s);
  assert.ok(at("certbot reconfigure") > at("systemctl enable --now nginx"), "the webroot switch runs before nginx is up");
  assert.ok(at("certbot reconfigure") > at("certbot certonly --standalone --expand"), "the --expand after the switch would undo it");
  assert.ok(/authenticator = webroot.*\n?.*fail=1/.test(sh), "the script's closing assertions do not check the renewal goes through nginx");
});

test("every port-80 server answers Let's Encrypt's check from the webroot", () => {
  for (const file of ["scripts/nginx/humanity.conf", "scripts/nginx/git.united-humanity.us.conf"]) {
    const servers = port80Servers(read(file));
    assert.ok(servers.length > 0, `${file} has no port-80 server`);
    for (const s of servers) {
      assert.ok(s.includes(`location /.well-known/acme-challenge/ { root ${WEBROOT}; }`), `${file}: a port-80 server does not answer the renewal check:\n${s}`);
    }
  }
  // The main site's is the default, so a name with no block of its own (the TURN name on the
  // certificate) is answered too, on IPv4 and IPv6.
  const main = port80Servers(read("scripts/nginx/humanity.conf"));
  assert.ok(main.some((s) => /listen 80 default_server;/.test(s) && /listen \[::\]:80 default_server;/.test(s)), "the main site's port-80 server is not the default on both IPv4 and IPv6");
});

// The address with www in front (2027-01-01) sends people on to the one without it, the page they asked for kept: with and without HTTPS.
// Nothing of the site itself is served under it: two addresses for one page would be two sign-ins and two sets of settings in the browser.
test("the www address sends people on to the address without it", () => {
  const www = fs.readFileSync(path.join(ROOT, "scripts", "nginx", "humanity.conf"), "utf8").split(/^server \{/m).slice(1).filter((s) => /server_name [^;]*\bwww\./.test(s));
  assert.deepEqual(www.map((s) => s.match(/listen ([^;]+);/)[1]), ["127.0.0.1:8443 ssl proxy_protocol", "80"]);
  for (const s of www) {
    assert.match(s, /server_name www\.united-humanity\.us;/);
    assert.match(s, /return 301 https:\/\/united-humanity\.us\$request_uri;/);
    assert.ok(!/\broot \/var\/www\/humanity\b|proxy_pass/.test(s), "nothing of the site");
  }
  assert.match(www[1], /acme-challenge/, "a certificate for it can be asked for");
});
