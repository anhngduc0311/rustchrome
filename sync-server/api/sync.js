// Vercel Serverless Function: /api/sync
// Supports Upstash Redis / Vercel KV REST API (zero npm dependencies).
// Required Environment Variables on Vercel:
//   - SYNC_SECRET: your chosen secret key (e.g. a strong random string)
//   - KV_REST_API_URL & KV_REST_API_TOKEN (auto-added when connecting Upstash Redis in Vercel Storage)
//     (also supports UPSTASH_REDIS_REST_URL & UPSTASH_REDIS_REST_TOKEN)

const REDIS_KEY = "rustchrome:bookmarks:v1";

function getRedisConfig() {
  const url = process.env.KV_REST_API_URL || process.env.UPSTASH_REDIS_REST_URL;
  const token = process.env.KV_REST_API_TOKEN || process.env.UPSTASH_REDIS_REST_TOKEN;
  return { url, token };
}

async function redisCommand(commandArgs) {
  const { url, token } = getRedisConfig();
  if (!url || !token) {
    throw new Error("Missing KV_REST_API_URL/KV_REST_API_TOKEN or UPSTASH_REDIS_REST_URL/UPSTASH_REDIS_REST_TOKEN");
  }
  const resp = await fetch(url, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify(commandArgs),
  });
  if (!resp.ok) {
    const text = await resp.text();
    throw new Error(`Redis error (${resp.status}): ${text}`);
  }
  return resp.json();
}

export default async function handler(req, res) {
  res.setHeader("Access-Control-Allow-Origin", "*");
  res.setHeader("Access-Control-Allow-Methods", "GET, POST, OPTIONS");
  res.setHeader("Access-Control-Allow-Headers", "Authorization, Content-Type");

  if (req.method === "OPTIONS") {
    return res.status(204).end();
  }

  const expectedSecret = process.env.SYNC_SECRET;
  if (!expectedSecret) {
    return res.status(500).json({ error: "Server chưa cấu hình biến môi trường SYNC_SECRET." });
  }

  const auth = req.headers.authorization || "";
  if (auth !== `Bearer ${expectedSecret}`) {
    return res.status(401).json({ error: "Sai mã bí mật (SYNC_SECRET)." });
  }

  try {
    if (req.method === "GET") {
      const data = await redisCommand(["GET", REDIS_KEY]);
      if (!data || data.result === null || data.result === undefined) {
        return res.status(200).json({ empty: true });
      }
      const parsed = typeof data.result === "string" ? JSON.parse(data.result) : data.result;
      return res.status(200).json(parsed);
    }

    if (req.method === "POST") {
      const body = typeof req.body === "string" ? JSON.parse(req.body) : req.body;
      if (!body || !Array.isArray(body.bookmarks)) {
        return res.status(400).json({ error: "Dữ liệu dấu trang không hợp lệ." });
      }

      const payload = {
        bookmarks: body.bookmarks,
        bookmark_folders: Array.isArray(body.bookmark_folders) ? body.bookmark_folders : [],
        bar_order: Array.isArray(body.bar_order) ? body.bar_order : [],
        updated_at: typeof body.updated_at === "number" && body.updated_at > 0
          ? body.updated_at
          : Math.floor(Date.now() / 1000),
      };

      await redisCommand(["SET", REDIS_KEY, JSON.stringify(payload)]);
      return res.status(200).json({ ok: true, updated_at: payload.updated_at });
    }

    return res.status(405).json({ error: "Method not allowed" });
  } catch (err) {
    return res.status(500).json({ error: err.message || "Lỗi server đồng bộ." });
  }
}

