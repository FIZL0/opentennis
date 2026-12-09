// F114: the account cloud save's server. One locked blob per account, in the SAVES KV namespace under its box name
// (64 hex characters: a hash the game makes from the account's public key). The game locks the blob with a key only
// the account code makes, so this sees a random name and ciphertext, nothing else; it keeps no logs or other fields.
//   GET  /v1/<box>  → 200 and the blob, or 404
//   PUT  /v1/<box>  → 204 (body: the blob, at most MAX bytes). F128: signed like a wipe, with the blob's hash in
//        what's signed: X-Sig is ed25519 over `hst-cloud/put/1/<box>/<at>/<sha-256 of the body, hex>`, so knowing a
//        box's name (or the account's public ID) isn't enough to overwrite it, and an overheard upload's signature
//        can't carry other contents.
//   DELETE /v1/<box> → 204 (F127, the website's Wipe): signed by the account's key. Headers: X-Key (the public key,
//        hex: its hash must be the box name), X-At (unix seconds, within WIPE_SKEW of now) and X-Sig (hex: ed25519
//        over `hst-cloud/wipe/1/<box>/<at>`), so only the code's holder can wipe the box, and an overheard wipe
//        can't be sent again later.
// Deploy: `npx wrangler deploy` here (wrangler.toml names the KV namespace). Test: `node test.mjs`.

export const MAX = 256 * 1024;
// How far a signed wipe's or upload's time may be from the server's (seconds).
export const SKEW = 600;
export const WIPE_SKEW = SKEW;
const BOX = /^\/v1\/([0-9a-f]{64})$/;
const HEX = /^(?:[0-9a-f]{2})+$/;
const METHODS = "GET, PUT, DELETE, OPTIONS";
const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": METHODS,
  "Access-Control-Allow-Headers": "Content-Type, X-Key, X-At, X-Sig",
  "Access-Control-Max-Age": "86400",
};

function answer(status, body = null, extra = {}) {
  return new Response(body, { status, headers: { ...CORS, "Cache-Control": "no-store", ...extra } });
}

const bytes = hex => Uint8Array.from(hex.match(/../g), b => parseInt(b, 16));
const hexOf = buf => [...new Uint8Array(buf)].map(b => b.toString(16).padStart(2, "0")).join("");

// Whether `request` carries the signature of the account whose box `box` is, sent just now, over
// `hst-cloud/<what>/1/<box>/<at>` and then `tail` (`/<more>` or nothing).
async function signed(request, box, what, tail, now) {
  const pub = request.headers.get("X-Key") ?? "", at = request.headers.get("X-At") ?? "", sig = request.headers.get("X-Sig") ?? "";
  if (pub.length !== 64 || !HEX.test(pub) || sig.length !== 128 || !HEX.test(sig) || !/^\d{1,12}$/.test(at)) return false;
  if (Math.abs(Number(at) - now) > SKEW) return false;
  const named = await crypto.subtle.digest("SHA-256", new Uint8Array([...new TextEncoder().encode("hst-cloud/box/1/"), ...bytes(pub)]));
  if (hexOf(named) !== box) return false;
  try {
    const key = await crypto.subtle.importKey("raw", bytes(pub), { name: "Ed25519" }, false, ["verify"]);
    return await crypto.subtle.verify({ name: "Ed25519" }, key, bytes(sig), new TextEncoder().encode(`hst-cloud/${what}/1/${box}/${at}${tail}`));
  } catch {
    return false;
  }
}

// Whether `request` is a wipe of box `box` signed by the account whose box it is, sent just now.
export async function wipeAllowed(request, box, now = Date.now() / 1000) {
  return signed(request, box, "wipe", "", now);
}

// F128: whether `request` is an upload of `blob` into box `box` signed by the account whose box it is, sent just now.
export async function putAllowed(request, box, blob, now = Date.now() / 1000) {
  return signed(request, box, "put", `/${hexOf(await crypto.subtle.digest("SHA-256", blob))}`, now);
}

export default {
  async fetch(request, env) {
    if (request.method === "OPTIONS") return answer(204);
    const m = BOX.exec(new URL(request.url).pathname);
    if (!m) return answer(404, "not found");
    const key = m[1];
    if (request.method === "GET") {
      const blob = await env.SAVES.get(key, "arrayBuffer");
      return blob === null ? answer(404, "no save") : answer(200, blob, { "Content-Type": "application/octet-stream" });
    }
    if (request.method === "PUT") {
      const said = Number(request.headers.get("Content-Length") || 0);
      if (said > MAX) return answer(413, "too big");
      const blob = await request.arrayBuffer();
      if (blob.byteLength > MAX) return answer(413, "too big");
      if (blob.byteLength < 29) return answer(400, "not a save");
      if (!(await putAllowed(request, key, blob))) return answer(403, "not signed by this box's account");
      await env.SAVES.put(key, blob);
      return answer(204);
    }
    if (request.method === "DELETE") {
      if (!(await wipeAllowed(request, key))) return answer(403, "not signed by this box's account");
      await env.SAVES.delete(key);
      return answer(204);
    }
    return answer(405, "method not allowed", { Allow: METHODS });
  },
};
