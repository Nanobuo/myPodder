import { test } from "node:test";
import assert from "node:assert/strict";
import { sha1 } from "../src/lib/sha1.ts";

const hex = (b: Uint8Array) => Array.from(b, (x) => x.toString(16).padStart(2, "0")).join("");
const enc = (s: string) => new TextEncoder().encode(s);

test("sha1 come crypto.subtle (vettori RFC e testi lunghi)", async () => {
  assert.equal(hex(sha1(enc("abc"))), "a9993e364706816aba3e25717850c26c9cd0d89d");
  assert.equal(hex(sha1(enc(""))), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
  for (const s of ["abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq", "x".repeat(55), "y".repeat(64), "è".repeat(100) + "1700000000"]) {
    const expected = hex(new Uint8Array(await crypto.subtle.digest("SHA-1", enc(s))));
    assert.equal(hex(sha1(enc(s))), expected, s.slice(0, 10));
  }
});
