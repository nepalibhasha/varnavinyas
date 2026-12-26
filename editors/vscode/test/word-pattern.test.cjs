const assert = require("node:assert/strict");
const test = require("node:test");
const { wordPattern } = require("../language-configuration.json");

const wordsIn = (text) => text.match(new RegExp(wordPattern, "g"));

test("words containing ZWNJ or ZWJ are one editor word", () => {
  const words = ["संसद्\u200cमा", "गर्\u200dयो", "जगत्\u200d", "घर"];
  assert.deepEqual(wordsIn(words.join(" ")), words);
});

test("joiners outside a halanta sequence are not words", () => {
  assert.equal(wordsIn("👩\u200d💻 \u200c"), null);
  assert.deepEqual(wordsIn("घर\u200d"), ["घर"]);
});
