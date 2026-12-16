import { ApiError, jsonInit, request } from "../../lib/http";

/**
 * Typed Vuln Watch operations and wire types.
 *
 * The types below mirror the JSON shapes frozen in Step 8 (see the
 * Vuln Watch README "API" section) — field names must not drift from
 * `MatchDetail`/enums on the server. Components import these
 * functions and types instead of calling `fetch` themselves, so
 * error handling and headers live in exactly one place.
 */

export type Ecosystem = "PyPI" | "npm" | "crates.io" | "Go";

export type Priority = "Critical" | "High" | "UpdateNow" | "Low";

export type MatchStatus = "new" | "acknowledged" | "ignored" | "fixed";

export interface Asset {
  id: number;
  name: string;
  ecosystem: Ecosystem;
  version: string;
  notes: string;
  created_at: string;
}

/** What you send to create/update an asset: an Asset minus server fields. */
export interface NewAssetInput {
  name: string;
  ecosystem: Ecosystem;
  version: string;
  notes: string;
}

export interface Vulnerability {
  id: string;
  summary: string;
  published: string | null;
  modified: string | null;
  severity: string | null;
  cvss_vector: string | null;
  in_kev: boolean;
  fixed_versions: string[];
  source: string;
  aliases: string[];
}

/** One match joined with its asset and vulnerability (server's MatchDetail). */
export interface MatchDetail {
  id: number;
  asset_id: number;
  vuln_id: string;
  status: MatchStatus;
  priority: Priority;
  first_seen: string;
  asset: Asset;
  vulnerability: Vulnerability;
}

/** The match row returned by PATCH /api/matches/{id}. */
export interface Match {
  id: number;
  asset_id: number;
  vuln_id: string;
  status: MatchStatus;
  priority: Priority;
  first_seen: string;
}

export interface SyncReport {
  assets_ok: number;
  assets_failed: number;
  new_matches: number;
  newly_fixed: number;
  skipped_records: number;
  kev_warning: string | null;
  errors: string[];
}

// ---------------------------------------------------------------------
// Assets
// ---------------------------------------------------------------------

export function listAssets(signal?: AbortSignal): Promise<Asset[]> {
  return request<Asset[]>("/api/assets", { signal });
}

export function createAsset(input: NewAssetInput): Promise<Asset> {
  return request<Asset>("/api/assets", jsonInit("POST", input));
}

export function updateAsset(id: number, input: NewAssetInput): Promise<Asset> {
  return request<Asset>(`/api/assets/${id}`, jsonInit("PUT", input));
}

export function deleteAsset(id: number): Promise<void> {
  return request<void>(`/api/assets/${id}`, { method: "DELETE" });
}

// ---------------------------------------------------------------------
// Matches + sync
// ---------------------------------------------------------------------

export interface ListMatchesParams {
  /**
   * Exact status to filter by, or "all" for every status (VW-10).
   * Omit for the server's default (active only).
   */
  status?: MatchStatus | "all";
  asset_id?: number;
}

export function listMatches(
  params: ListMatchesParams = {},
  signal?: AbortSignal,
): Promise<MatchDetail[]> {
  const query = new URLSearchParams();
  if (params.status !== undefined) query.set("status", params.status);
  if (params.asset_id !== undefined) query.set("asset_id", String(params.asset_id));
  const suffix = query.toString();
  return request<MatchDetail[]>(
    suffix ? `/api/matches?${suffix}` : "/api/matches",
    { signal },
  );
}

export function listAssetMatches(
  assetId: number,
  signal?: AbortSignal,
): Promise<MatchDetail[]> {
  return request<MatchDetail[]>(`/api/assets/${assetId}/matches`, { signal });
}

/**
 * Set a match's status. The parameter type deliberately excludes
 * "fixed" — only sync may set that, and TypeScript enforces it here
 * at compile time (the server also rejects it with 400).
 */
export function patchMatchStatus(
  id: number,
  status: Exclude<MatchStatus, "fixed">,
): Promise<Match> {
  return request<Match>(`/api/matches/${id}`, jsonInit("PATCH", { status }));
}

export async function sync(): Promise<SyncReport> {
  // The `{}` body exists solely so request() sends
  // `Content-Type: application/json`: the server requires it on sync
  // too (VW-01), which is what stops a cross-site simple request from
  // triggering a sync. The server ignores the body's contents.
  try {
    return await request<SyncReport>("/api/sync", jsonInit("POST", {}));
  } catch (error) {
    if (error instanceof ApiError && error.status === 409) {
      throw new ApiError(409, "a sync is already running");
    }
    throw error;
  }
}
