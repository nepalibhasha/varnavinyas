import test from 'node:test';
import assert from 'node:assert/strict';
import { getWordAtCursor } from '../js/utils.js';

for (const [name, word] of [['ZWNJ', 'संसद्\u200cमा'], ['ZWJ', 'गर्\u200dयो']]) {
  test(`a click anywhere in a ${name} word selects the whole word`, () => {
    const text = `आज ${word} छ।`;
    const start = text.indexOf(word);
    const end = start + word.length;
    for (let pos = start; pos <= end; pos++) {
      assert.deepEqual(getWordAtCursor(text, pos), { word, start, end }, `position ${pos}`);
    }
  });
}

test('word selection still stops at spaces, danda and the end of text', () => {
  assert.deepEqual(getWordAtCursor('घर छ।', 4), { word: 'छ', start: 3, end: 4 });
  assert.equal(getWordAtCursor('घर  छ', 3), null);
  assert.equal(getWordAtCursor('', 0), null);
  assert.equal(getWordAtCursor('घर', 9), null);
});
