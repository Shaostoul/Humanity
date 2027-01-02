// An open question as the website signs it (2027-01-01, docs/design/votes-with-choices.md).
//
// Run: node --test scripts/tests/open-question-web.test.js
//
//  1. Its bytes are the app's: scripts/tests/fixtures/open-question-v1.json holds questions and their signed payloads,
//     and humanity-protocol's open_votes.rs writes and reads the same ones.
//  2. A vote names one of the question's own answers; on any other proposal yes, no or abstain, as before.
//
// Seen red (2027-01-01): an answer's `about` or its picture left out (1), and a vote for an answer that is not there let
// through (2).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const ROOT = path.join(__dirname, '..', '..');
const load = () => import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'pq-object.js')));
const fixture = require('./fixtures/open-question-v1.json');

test('a question is the same bytes as in the app', async () => {
  const { openQuestionPayload } = await load();
  assert.ok(fixture.cases.length >= 2);
  for (const c of fixture.cases) {
    assert.strictEqual(Buffer.from(openQuestionPayload(c.question, c.opens_at)).toString('hex'), c.payload_hex, c.question.title);
  }
});

test('a vote names one of the answers', async () => {
  const { voteV1Payload } = await load();
  const ids = fixture.cases[0].question.choices.map((c) => c.id);
  assert.doesNotThrow(() => voteV1Payload('blue', ids));
  assert.throws(() => voteV1Payload('yes', ids), /choice must be/);
  assert.doesNotThrow(() => voteV1Payload('yes'));
  assert.throws(() => voteV1Payload('blue'), /choice must be/);
});

test('the last day of what has none is one a browser can hold', async () => {
  const { NO_END } = await load();
  assert.ok(Number.isSafeInteger(NO_END) && !Number.isNaN(new Date(NO_END).getTime()));
  const rust = require('node:fs').readFileSync(path.join(ROOT, 'crates/humanity-protocol/src/open_votes.rs'), 'utf8');
  assert.strictEqual(Number(/NO_END: i64 = ([\d_]+);/.exec(rust)[1].replace(/_/g, '')), NO_END, 'the app has the same one');
});
