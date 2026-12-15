// F114: the cloud save server's checks against an in-memory KV (`node test.mjs`; no Cloudflare account needed).
// F127: and the website's side (web/site.js `cloud`): the same box, lock and tag the game makes from a code, and a
// signed wipe.
import assert from "node:assert/strict";
import worker, { MAX, WIPE_SKEW, SKEW, putAllowed } from "./worker.js";
import { cloud } from "../../web/site.js";

const store = new Map();
const env = {
  SAVES: {
    async get(k) { return store.has(k) ? store.get(k) : null; },
    async put(k, v) { store.set(k, v); },
    async delete(k) { store.delete(k); },
  },
};
const box = "ab".repeat(32);
const at = (path, init) => worker.fetch(new Request(`https://x${path}`, init), env);

assert.equal((await at(`/v1/${box}`)).status, 404, "an empty box");
// F128: uploads are signed by the box's account (net/cloud_save.rs upload_proof); `put` signs with account `acct`
const enc = new TextEncoder();
const hex = buf => [...new Uint8Array(buf)].map(b => b.toString(16).padStart(2, "0")).join("");
async function put(acct, body, { into = acct.box, when = Math.floor(Date.now() / 1000), signed = body } = {}) {
  const hash = hex(await crypto.subtle.digest("SHA-256", signed));
  const sig = await crypto.subtle.sign({ name: "Ed25519" }, acct.sign, enc.encode(`hst-cloud/put/1/${into}/${when}/${hash}`));
  return at(`/v1/${into}`, { method: "PUT", body, headers: { "X-Key": hex(acct.pub), "X-At": `${when}`, "X-Sig": hex(sig) } });
}
const k = await cloud.keys(cloud.canonical("HST-7K3Q-9XMF-2PDA-V4CE"));
const other = await cloud.keys(cloud.canonical("HST-7K3Q-9XMF-2PDA-V4CF"));
const blob = new Uint8Array(64).map((_, i) => i);
assert.equal((await at(`/v1/${k.box}`, { method: "PUT", body: blob })).status, 403, "an unsigned upload");
assert.equal((await put(other, blob, { into: k.box })).status, 403, "another account's signature");
assert.equal((await put(k, blob, { signed: new Uint8Array(64) })).status, 403, "a signature over other contents");
assert.equal((await put(k, blob, { when: Math.floor(Date.now() / 1000) - SKEW - 5 })).status, 403, "an old upload sent again");
assert.equal(store.has(k.box), false, "nothing stored");
assert.equal((await put(k, blob)).status, 204, "a blob stored");
const r = await at(`/v1/${k.box}`);
assert.equal(r.status, 200);
assert.deepEqual(new Uint8Array(await r.arrayBuffer()), blob, "the same bytes back");
assert.equal(r.headers.get("Access-Control-Allow-Origin"), "*", "the browser build may read it");
assert.equal((await put(k, new Uint8Array(MAX + 1))).status, 413, "too big");
assert.equal((await put(k, new Uint8Array(4))).status, 400, "too small");
// the game's signature on a fixed upload (net/cloud_save_tests.rs GAME_PUT_SIG) passes here
const GAME_PUT_SIG = "ad2d2dab98ab0218148441e54cd5c9c7092a8d5b268d780d92e951e1834b33e1794d075c2fd5e9ebaa5c70819bf37230c12b7a4051c1881fdc2ba8be16edee07";
const fixed = enc.encode("hst-cloud test blob, 29 bytes or more");
const gameReq = new Request(`https://x/v1/${k.box}`, { method: "PUT", headers: { "X-Key": hex(k.pub), "X-At": "1765000000", "X-Sig": GAME_PUT_SIG } });
assert.equal(await putAllowed(gameReq, k.box, fixed, 1765000000), true, "the game's upload signature");
assert.equal(await putAllowed(gameReq, k.box, fixed, 1765000000 + SKEW + 1), false, "and not long after");
store.delete(k.box);
assert.equal((await at(`/v1/NOTHEX`)).status, 404, "a bad box name");
assert.equal((await at(`/v1/${box}`, { method: "DELETE" })).status, 403, "an unsigned wipe");
assert.equal((await at(`/v1/${box}`, { method: "POST" })).status, 405);
assert.equal((await at(`/v1/${box}`, { method: "OPTIONS" })).status, 204, "the browser's preflight");

// F127: a code typed any which way is the same account (net/account.rs canonical)
assert.equal(cloud.canonical("hst-7k3q 9xmf-2pda-v4ce"), "7K3Q9XMF2PDAV4CE");
assert.equal(cloud.canonical("HST-OOII-2233-4455-66LL"), "0011223344556611", "O is 0, I and L are 1");
for (const bad of ["", "HST-0011-2233-4455", "HST-0011-2233-4455-667U", "hello"]) assert.equal(cloud.canonical(bad), null, bad);
const fresh = cloud.fresh();
assert.equal(cloud.canonical(cloud.shown(fresh)), fresh, "a made code reads back");
assert.match(cloud.shown(fresh), /^HST(-[0-9A-HJKMNP-TV-Z]{4}){4}$/);

// the game's own numbers for HST-7K3Q-9XMF-2PDA-V4CE (net/cloud_save.rs id(), box_id(), seal())
const GAME_ID = "i8uwe6tai56dmppe5sxadys6ap6wanyhebsg3p68jd5gxp7gs8py";
const GAME_BOX = "d2ad9a7221d76b5446b18786cc1f2f6a082b1a2f64d8b9d3ab8090cd1e7fa4d9";
const GAME_BLOB = "29b5b00e5f3d093b7a36fa6f531914ab0ca2992f317a30fb4ea8f6db832d19694167281f49160359266bcd9a66bdd3abe01288106d31c063aa5603a04993c71a30744ede4112927065f6db763cf93d7b442b23e3915b6f8a3184f06c1a";
assert.equal(cloud.z32(k.pub), GAME_ID, "the account ID");
assert.equal(k.tag, `#${GAME_ID.slice(0, 6).toUpperCase()}`, "the tag the boards show");
assert.equal(k.box, GAME_BOX, "the box's name");
const fromGame = await cloud.open(k, Uint8Array.from(GAME_BLOB.match(/../g), b => parseInt(b, 16)));
assert.deepEqual(fromGame, { t: 1765000000000000, f: { career: '{"Ann":{"matches":3}}' } }, "a save the game locked opens here");
assert.equal(cloud.summary(fromGame.f), "3 matches played");
assert.equal(cloud.summary({ challenge: '{"states":["cleared","seen","cleared","locked"]}', gauntlet: '{"best":{"wins":1,"start":0,"top":0}}' }),
  "Challenge 2 / 4 cleared · Gauntlet best 1 win");
assert.equal(await cloud.open(other, await cloud.seal(k, fromGame)), null, "another account's lock doesn't open it");

// a wipe: only signed by the box's own account, and only now
const net = globalThis.fetch;
globalThis.fetch = (url, init) => worker.fetch(new Request(url, init), env);
try {
  await env.SAVES.put(k.box, await cloud.seal(k, fromGame));
  assert.deepEqual(await cloud.open(k, await cloud.fetch(k, "https://x")), fromGame, "the page reads the box");
  const now = Math.floor(Date.now() / 1000);
  // another account's signature on this box
  await assert.rejects(cloud.wipe({ ...other, box: k.box }, "https://x"), /403/);
  await assert.rejects(cloud.wipe(k, "https://x", now - WIPE_SKEW - 5), /403/, "an old wipe sent again");
  assert.ok(store.has(k.box), "still there");
  await cloud.wipe(k, "https://x");
  assert.equal(store.has(k.box), false, "wiped");
  assert.equal(await cloud.fetch(k, "https://x"), null, "the page sees no save");
} finally {
  globalThis.fetch = net;
}
console.log("cloud-save worker: ok");
