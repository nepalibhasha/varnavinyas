const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const test = require("node:test");
const minimatch = require("minimatch");

test("language-client globs still match ordinary file paths", () => {
  assert.equal(minimatch("documents/example.np", "**/*.np"), true);
  assert.equal(minimatch("documents/example.txt", "**/*.np"), false);
});

test("non-matching globstars complete without combinatorial backtracking", () => {
  // CVE-2026-27903: keep the adversarial match in a process with a time limit.
  const result = spawnSync(
    process.execPath,
    [
      "-e",
      `const minimatch = require(process.argv[1]);
       const matched = minimatch("a/".repeat(30) + "c", "**/a/".repeat(13) + "b");
       process.exit(matched ? 1 : 0);`,
      require.resolve("minimatch"),
    ],
    { timeout: 5000, encoding: "utf8" },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});
