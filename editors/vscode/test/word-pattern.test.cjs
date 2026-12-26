const assert = require("node:assert/strict");
const test = require("node:test");
const { wordPattern } = require("../language-configuration.json");

test("words joined with ZWNJ or ZWJ are one editor word", () => {
  const words = "संसद्\u200cमा गर्\u200dयो घर".split(" ");
  assert.deepEqual(words.join(" ").match(new RegExp(wordPattern, "g")), words);
});
