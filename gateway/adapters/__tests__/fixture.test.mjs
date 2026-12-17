// Tests for fixture-echo adapter

import {
  ADAPTER_NAME,
  FIXTURE_INDICATOR,
  STATES,
  matchUrl,
  clickSequence,
  waitForCompletion,
  captureTranscript,
  latch423,
  is423Latched,
  get423Reason,
  isActivated,
  captureBaseline,
} from '../fixture.mjs';

import assert from 'node:assert';

// Test: URL matching
{
  // Valid fixture URLs
  assert.strictEqual(matchUrl('http://127.0.0.1:3000/fixture-echo/test'), true);
  assert.strictEqual(matchUrl('https://127.0.0.1:8080/fixture-echo/foo/bar'), true);

  // Invalid: wrong scheme
  assert.strictEqual(matchUrl('ws://127.0.0.1:3000/fixture-echo/test'), false);
  assert.strictEqual(matchUrl('ftp://127.0.0.1:3000/fixture-echo/test'), false);

  // Invalid: wrong host
  assert.strictEqual(matchUrl('http://localhost:3000/fixture-echo/test'), false);
  assert.strictEqual(matchUrl('http://192.168.1.1:3000/fixture-echo/test'), false);

  // Invalid: query string
  assert.strictEqual(matchUrl('http://127.0.0.1:3000/fixture-echo/test?foo=bar'), false);

  // Invalid: fragment
  assert.strictEqual(matchUrl('http://127.0.0.1:3000/fixture-echo/test#section'), false);

  // Invalid: path doesn't match
  assert.strictEqual(matchUrl('http://127.0.0.1:3000/other/test'), false);

  console.log('URL matching tests: PASS');
}

// Test: captureBaseline
{
  const baseline = captureBaseline();
  assert.ok(baseline.timestamp > 0);
  assert.deepStrictEqual(baseline.transcripts, []);
  assert.strictEqual(baseline.state, STATES.INACTIVE);
  assert.strictEqual(baseline.invioInCorso, false);
  console.log('captureBaseline test: PASS');
}

// Test: isActivated defaults to false
{
  assert.strictEqual(isActivated(), false);
  console.log('isActivated default: PASS');
}

// Test: latch423
{
  // First latch should succeed
  assert.strictEqual(latch423('timeout'), true);
  assert.strictEqual(is423Latched(), true);
  assert.strictEqual(get423Reason(), 'timeout');

  // Second latch should fail (already latched, no retry)
  assert.strictEqual(latch423('another reason'), false);
  assert.strictEqual(get423Reason(), 'timeout'); // original reason preserved
  console.log('latch423 tests: PASS');
}

// Test: STATES constants
{
  assert.strictEqual(STATES.INACTIVE, 'inattivo');
  assert.strictEqual(STATES.ACTIVE, 'attivo');
  console.log('STATES constants: PASS');
}

// Test: ADAPTER_NAME and FIXTURE_INDICATOR
{
  assert.strictEqual(ADAPTER_NAME, 'fixture-echo');
  assert.strictEqual(FIXTURE_INDICATOR, 'fixture-echo');
  console.log('Adapter name/indicator: PASS');
}

console.log('\nAll tests passed!');