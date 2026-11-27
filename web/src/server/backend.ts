// Server only: imported solely from createServerFn handlers.
const BASE = process.env.API_URL ?? "http://127.0.0.1:3000";

interface ApiErrorBody {
  code?: string;
  message?: string;
}

/** Calls the Rust API. Throws an Error whose message is safe to show to users. */
export async function backend<T>(
  path: string,
  init: { method?: string; json?: unknown; headers?: Record<string, string> } = {},
): Promise<T> {
  let res: Response;
  try {
    res = await fetch(`${BASE}${path}`, {
      method: init.method ?? "GET",
      headers: {
        ...(init.json ? { "content-type": "application/json" } : {}),
        ...init.headers,
      },
      body: init.json ? JSON.stringify(init.json) : undefined,
    });
  } catch {
    throw new Error("Can't reach the deals API. Make sure the Rust server is running.");
  }

  if (!res.ok) {
    const body = (await res.json().catch(() => null)) as ApiErrorBody | null;
    if (res.status === 429) {
      const wait = Number(res.headers.get("retry-after"));
      throw new Error(
        wait
          ? `CheapShark is limiting requests. Try again in ${wait} seconds.`
          : "CheapShark is limiting requests. Try again in a moment.",
      );
    }
    throw new Error(body?.message ?? `Request failed (${res.status})`);
  }
  return (res.status === 204 || res.status === 202 ? undefined : await res.json()) as T;
}
