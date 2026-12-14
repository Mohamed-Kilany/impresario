"use strict";

const assert = require("node:assert/strict");
const test = require("node:test");

const { posixQuote, shellQuote, windowsQuote } = require("../out/shell");

test("posixQuote keeps spaces, backslashes and dollar signs literal", () => {
  assert.equal(
    posixQuote("/tmp/plays/my play\\name $HOME.play"),
    "'/tmp/plays/my play\\name $HOME.play'"
  );
});

test("posixQuote escapes embedded single quotes", () => {
  assert.equal(posixQuote("it's"), "'it'\\''s'");
});

test("windowsQuote keeps backslashes and doubles embedded quotes", () => {
  assert.equal(
    windowsQuote('C:\\TV\\a"b.play'),
    '"C:\\TV\\a""b.play"'
  );
});

test("shellQuote follows the host platform", () => {
  assert.equal(
    shellQuote("a b"),
    process.platform === "win32" ? '"a b"' : "'a b'"
  );
});
