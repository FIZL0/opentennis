// F114: the cloud save server's checks against an in-memory KV (`node test.mjs`; no Cloudflare account needed).
import assert from "node:assert/strict";
import worker, { MAX } from "./worker.js";

const store = new Map();
const env = {
  SAVES: {
    async get(k) { return store.has(k) ? store.get(k) : null; },
    async put(k, v) { store.set(k, v); },
  },
};
const box = "ab".repeat(32);
const at = (path, init) => worker.fetch(new Request(`https://x${path}`, init), env);

assert.equal((await at(`/v1/${box}`)).status, 404, "an empty box");
const blob = new Uint8Array(64).map((_, i) => i);
assert.equal((await at(`/v1/${box}`, { method: "PUT", body: blob })).status, 204, "a blob stored");
const r = await at(`/v1/${box}`);
assert.equal(r.status, 200);
assert.deepEqual(new Uint8Array(await r.arrayBuffer()), blob, "the same bytes back");
assert.equal(r.headers.get("Access-Control-Allow-Origin"), "*", "the browser build may read it");
assert.equal((await at(`/v1/${box}`, { method: "PUT", body: new Uint8Array(MAX + 1) })).status, 413, "too big");
assert.equal((await at(`/v1/${box}`, { method: "PUT", body: new Uint8Array(4) })).status, 400, "too small");
assert.equal((await at(`/v1/NOTHEX`)).status, 404, "a bad box name");
assert.equal((await at(`/v1/${box}`, { method: "DELETE" })).status, 405);
assert.equal((await at(`/v1/${box}`, { method: "OPTIONS" })).status, 204, "the browser's preflight");
console.log("cloud-save worker: ok");
