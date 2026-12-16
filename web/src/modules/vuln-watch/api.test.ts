import { afterEach, expect, it, vi } from "vitest";
import { deleteAsset, listMatches, sync } from "./api";

afterEach(() => {
  vi.unstubAllGlobals();
});

it("sends JSON to the same-origin sync endpoint and recognizes conflicts", async () => {
  const fetchMock = vi.fn<typeof fetch>().mockResolvedValue(new Response(null, { status: 409 }));
  vi.stubGlobal("fetch", fetchMock);

  await expect(sync()).rejects.toMatchObject({
    status: 409,
    message: "a sync is already running",
  });
  const [url, init] = fetchMock.mock.calls[0];
  expect(url).toBe("/api/sync");
  expect(init).toMatchObject({ method: "POST", body: "{}" });
  expect(new Headers(init?.headers).get("content-type")).toBe("application/json");
});

it("forwards filters and cancellation, and accepts an empty DELETE response", async () => {
  const fetchMock = vi.fn<typeof fetch>()
    .mockResolvedValueOnce(new Response("[]"))
    .mockResolvedValueOnce(new Response(null, { status: 204 }));
  vi.stubGlobal("fetch", fetchMock);

  const { signal } = new AbortController();
  await expect(listMatches({ status: "all", asset_id: 7 }, signal)).resolves.toEqual([]);
  expect(fetchMock.mock.calls[0][0]).toBe("/api/matches?status=all&asset_id=7");
  expect(fetchMock.mock.calls[0][1]?.signal).toBe(signal);
  await expect(deleteAsset(7)).resolves.toBeUndefined();
  expect(fetchMock).toHaveBeenLastCalledWith("/api/assets/7", expect.objectContaining({ method: "DELETE" }));
});
