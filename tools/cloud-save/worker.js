// F114: the account cloud save's server. One locked blob per account, in the SAVES KV namespace under its box name
// (64 hex characters: a hash the game makes from the account's public key). The game locks the blob with a key only
// the account code makes, so this sees a random name and ciphertext, nothing else; it keeps no logs or other fields.
//   GET  /v1/<box>  → 200 and the blob, or 404
//   PUT  /v1/<box>  → 204 (body: the blob, at most MAX bytes)
// Deploy: `npx wrangler deploy` here (wrangler.toml names the KV namespace). Test: `node test.mjs`.

export const MAX = 256 * 1024;
const BOX = /^\/v1\/([0-9a-f]{64})$/;
const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, PUT, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type",
  "Access-Control-Max-Age": "86400",
};

function answer(status, body = null, extra = {}) {
  return new Response(body, { status, headers: { ...CORS, "Cache-Control": "no-store", ...extra } });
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
      await env.SAVES.put(key, blob);
      return answer(204);
    }
    return answer(405, "method not allowed", { Allow: "GET, PUT, OPTIONS" });
  },
};
