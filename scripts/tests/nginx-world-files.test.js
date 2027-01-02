// THE GAME'S WORLD FROM OUR OWN SERVER HAS A CEILING (2027-01-01, scripts/nginx/humanity.conf): however many people
// ask, a month of it stays within a good third of the server's 3,000 GB, so the chat and the website keep the rest.
//
//   node --test scripts/tests/nginx-world-files.test.js
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const CONF = fs.readFileSync(path.join(ROOT, 'scripts', 'nginx', 'humanity.conf'), 'utf8').replace(/\r\n/g, '\n').replace(/^\s*#.*$/gm, '');

/** The location that answers for `address` among those for the releases: nginx takes a pattern before a folder. */
function locationOf(address) {
  for (const m of CONF.matchAll(/\n    location ~ (\S+) \{([\s\S]*?)\n    \}/g)) {
    if (new RegExp(m[1]).test(address)) return m[2];
  }
  return CONF.match(/\n    location \/releases\/ \{([\s\S]*?)\n    \}/)[1];
}

// Seen red 2027-01-01 with limit_rate taken out of the location: "the whole package goes out as fast as it can".
test("the whole package has a ceiling a month, and nothing else of a release does", () => {
  const whole = locationOf('/releases/v0.1602.0/HumanityOS-linux-x64-whole.zip');
  const rate = whole.match(/limit_rate (\d+)k;/), many = whole.match(/limit_conn world_files (\d+);/);
  assert.ok(rate && many, 'the whole package goes out as fast as it can');
  assert.match(CONF, /\nlimit_conn_zone \$server_name zone=world_files:/, 'counted for the whole server, not for each person');
  const month = Number(rate[1]) * 1024 * Number(many[1]) * 86400 * 30.5;
  assert.ok(month < 1100e9, `a month of it is ${Math.round(month / 1e9)} GB`);
  for (const name of ['HumanityOS-linux-x64.zip', 'HumanityOS-linux-x64.tar.gz', 'HumanityOS-windows-x64.exe', 'data-manifest-v0.1602.0.json']) {
    assert.doesNotMatch(locationOf('/releases/v0.1602.0/' + name), /limit_/, name);
  }
});

// The app asks GitHub first, and this server only after GitHub brought nothing several times in a row.
test('the app asks GitHub first, and our server only in an emergency', () => {
  const rules = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'updater', 'large_download.json'), 'utf8'));
  assert.ok(rules.own_server_after_tries >= 3, 'our server is asked after ' + rules.own_server_after_tries + ' tries');
});
