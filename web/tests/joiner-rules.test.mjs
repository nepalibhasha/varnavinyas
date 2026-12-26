import test from 'node:test';
import assert from 'node:assert/strict';
import { getReferenceTargetForRule, RULES_SECTIONS } from '../js/rules-data.js';

test('joiner rule codes open their own reference entries', () => {
  const ids = RULES_SECTIONS.flatMap(s => s.referenceTargets || []).map(t => t.id);
  for (const [code, id] of [['ra-ya-ZWJ', 'ra-ya-zwj'], ['3(ङ)-विभक्ति-ZWNJ', 'nga-vibhakti-zwnj']]) {
    assert.equal(getReferenceTargetForRule(code, 'Halanta').targetId, id);
    assert.ok(ids.includes(id), id);
  }
});
