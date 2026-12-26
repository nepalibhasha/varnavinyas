import test from 'node:test';
import assert from 'node:assert/strict';
import { getWordAtCursor } from '../js/utils.js';

for (const [name, word] of [
  ['ZWNJ', 'संसद्\u200cमा'],
  ['ZWJ', 'गर्\u200dयो'],
  ['word-final joiner', 'जगत्\u200d'],
  ['plain', 'नमस्ते'],
]) {
  test(`a click anywhere in a word selects all of it: ${name}`, () => {
    const text = `आज ${word} छ।`;
    const start = text.indexOf(word);
    const end = start + word.length;
    for (let pos = start; pos <= end; pos++) {
      assert.deepEqual(getWordAtCursor(text, pos), { word, start, end }, `position ${pos}`);
    }
  });
}

test('a joiner without consonant + halanta before it is not part of a word', () => {
  const emoji = '👩\u200d💻';
  for (let pos = 0; pos <= emoji.length; pos++) {
    assert.equal(getWordAtCursor(emoji, pos), null, `position ${pos}`);
  }
  assert.equal(getWordAtCursor('\u200c', 0), null);
  assert.deepEqual(getWordAtCursor('घर\u200d', 1), { word: 'घर', start: 0, end: 2 });
  assert.deepEqual(getWordAtCursor('क्\u200d\u200dष', 0), { word: 'क्', start: 0, end: 2 });
});

test('selection still stops at spaces, danda and the end of text', () => {
  assert.deepEqual(getWordAtCursor('घर छ।', 4), { word: 'छ', start: 3, end: 4 });
  assert.equal(getWordAtCursor('घर  छ', 3), null);
  assert.equal(getWordAtCursor('', 0), null);
  assert.equal(getWordAtCursor('घर', 9), null);
});
