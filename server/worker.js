const MAX_BATCH_CHARACTERS = 1_500_000;
const BATCHES_PER_RESPONSE = 4;

export default {
  async fetch(request, { DATABASE }) {
    const url = new URL(request.url);
    const after = Number(url.searchParams.get("after"));
    if (request.method !== "POST" || url.pathname !== "/sync" || !Number.isSafeInteger(after)) {
      return new Response(null, { status: 404 });
    }
    if (!(await isOwner(request, DATABASE))) {
      return new Response(null, { status: 403 });
    }
    if (Number(request.headers.get("Content-Length") ?? Infinity) > MAX_BATCH_CHARACTERS) {
      return new Response(null, { status: 413 });
    }
    const encrypted = await request.text();
    if (encrypted !== "") {
      await DATABASE.prepare("INSERT INTO batches (encrypted) VALUES (?)").bind(encrypted).run();
    }
    const { results } = await DATABASE.prepare(
      "SELECT sequence, encrypted FROM batches WHERE sequence > ? ORDER BY sequence LIMIT ?",
    )
      .bind(after, BATCHES_PER_RESPONSE)
      .all();
    return new Response(results.map((batch) => `${batch.sequence} ${batch.encrypted}\n`).join(""));
  },
};

async function isOwner(request, database) {
  const token = request.headers.get("Authorization")?.match(/^Bearer ([0-9a-f]{64})$/)?.[1];
  if (token === undefined) {
    return false;
  }
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(token));
  const sha256 = new Uint8Array(digest).toHex();
  const owner = (await savedOwner(database)) ?? (await claim(database, sha256));
  const encoder = new TextEncoder();
  return crypto.subtle.timingSafeEqual(encoder.encode(owner), encoder.encode(sha256));
}

function savedOwner(database) {
  return database.prepare("SELECT token_sha256 FROM owner").first("token_sha256");
}

async function claim(database, sha256) {
  await database
    .prepare("INSERT OR IGNORE INTO owner (id, token_sha256) VALUES (1, ?)")
    .bind(sha256)
    .run();
  return savedOwner(database);
}
