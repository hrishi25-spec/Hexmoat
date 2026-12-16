/** Server errors are always `{"error": "..."}` — see the server's ApiError. */
interface ErrorBody {
  error: string;
}

/**
 * An error from the API, carrying the HTTP status so callers can
 * distinguish e.g. 409 conflicts from 400 validation problems.
 * `message` is the server's error string (safe to show the user —
 * the server never puts driver details or paths in it).
 */
export class ApiError extends Error {
  readonly status: number;

  constructor(status: number, message: string) {
    super(message);
    this.name = "ApiError";
    this.status = status;
  }
}

/**
 * One fetch with our rules baked in:
 * - any request WITH a body sends `Content-Type: application/json`
 *   (the server rejects other types with 415);
 * - non-2xx responses parse the `{"error": ...}` body and throw an
 *   ApiError carrying that message;
 * - a network-level failure (server down) becomes an ApiError with
 *   status 0 and an explanation, instead of fetch's TypeError.
 */
export async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const headers = new Headers(init?.headers);
  const hasBody = init?.body !== undefined && init?.body !== null;
  if (hasBody) {
    headers.set("Content-Type", "application/json");
  }

  let response: Response;
  try {
    response = await fetch(path, { ...init, headers });
  } catch {
    throw new ApiError(0, "Could not reach the server. Is the backend running?");
  }

  if (!response.ok) {
    let message = `Request failed (${response.status})`;
    try {
      const body = (await response.json()) as Partial<ErrorBody>;
      if (typeof body.error === "string" && body.error !== "") {
        message = body.error;
      }
    } catch {
      // Non-JSON error body (e.g. a proxy error page): keep the generic message.
    }
    throw new ApiError(response.status, message);
  }

  if (response.status === 204) {
    // No Content (DELETE): nothing to parse.
    return undefined as T;
  }
  return (await response.json()) as T;
}

/**
 * Human-readable message for anything a mutation/query throws:
 * our ApiError's server-provided message, or a safe fallback.
 * (The raw thrown value might be a TypeError etc. — never render
 * that to the user.)
 */
export function errorMessage(err: unknown): string {
  return err instanceof ApiError
    ? err.message
    : "Something went wrong. Please try again.";
}

export function jsonInit(method: string, payload: unknown): RequestInit {
  return { method, body: JSON.stringify(payload) };
}
