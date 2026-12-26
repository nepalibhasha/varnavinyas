import test from 'node:test';
import assert from 'node:assert/strict';
import { canBulkApplyDiagnostic } from '../js/corrections.js';
import { getReferenceTargetForRule, RULES_SECTIONS } from '../js/rules-data.js';

test('the ZWNJ suggestion has its own reference entry and is left out of Fix All', () => {
  const code = 'typography-halanta-zwnj';
  assert.equal(getReferenceTargetForRule(code, 'Halanta').targetId, code);
  const target = RULES_SECTIONS.flatMap(s => s.referenceTargets || []).find(t => t.id === code);
  assert.match(target.summary, /प्रज्ञाको नियम होइन/);
  assert.equal(canBulkApplyDiagnostic({ kind: 'Variant', rule_code: code, category_code: 'Halanta',
    incorrect: 'संसद्मा', correction: 'संसद्\u200cमा', confidence: 0.7 }), false);
});
