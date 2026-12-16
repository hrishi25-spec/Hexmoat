import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "../lib/http";
import * as api from "../modules/vuln-watch/api";
import type { SyncReport } from "../modules/vuln-watch/api";
import App from "./App";
import { deferred, makeAsset, makeMatch, renderWithClient } from "../modules/vuln-watch/test-utils";

vi.mock("../modules/vuln-watch/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../modules/vuln-watch/api")>();
  return {
    ...actual,
    listAssets: vi.fn(),
    listMatches: vi.fn(),
    sync: vi.fn(),
  };
});

const listAssetsMock = vi.mocked(api.listAssets);
const listMatchesMock = vi.mocked(api.listMatches);
const syncMock = vi.mocked(api.sync);

const REPORT: SyncReport = {
  assets_ok: 1,
  assets_failed: 0,
  new_matches: 0,
  newly_fixed: 0,
  skipped_records: 0,
  kev_warning: null,
  errors: [],
};

describe("Security Hub shell", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    listAssetsMock.mockResolvedValue([makeAsset()]);
    listMatchesMock.mockResolvedValue([makeMatch()]);
  });

  it("opens on Vuln Watch and keeps the active view and watchlist count visible", async () => {
    renderWithClient(<App />);
    expect(screen.getByRole("heading", { level: 1, name: "Security Hub" })).toBeVisible();
    expect(screen.getByText("Vuln Watch")).toBeVisible();
    const nav = within(screen.getByRole("navigation", { name: "Vuln Watch views" }));
    const dashboard = nav.getByRole("button", { name: "Dashboard" });
    const watchlist = nav.getByRole("button", { name: /Watchlist/ });
    expect(await within(watchlist).findByText("1")).toBeVisible();
    expect(dashboard).toHaveAttribute("aria-pressed", "true");
    fireEvent.click(watchlist);
    expect(watchlist).toHaveAttribute("aria-pressed", "true");
    expect(dashboard).toHaveAttribute("aria-pressed", "false");
    expect(screen.getByText("Add watched asset")).toBeVisible();
  });

  it("clears the previous result when another sync is already running", async () => {
    syncMock.mockResolvedValueOnce(REPORT).mockRejectedValueOnce(new ApiError(409, "Conflict"));
    renderWithClient(<App />);
    const syncNow = await screen.findByRole("button", { name: /Sync now/ });
    fireEvent.click(syncNow);
    expect(await screen.findByText("Sync completed")).toBeVisible();
    fireEvent.click(syncNow);
    expect(await screen.findByText("A sync is already running.")).toBeVisible();
    expect(screen.queryByText("Sync completed")).not.toBeInTheDocument();
  });

  it("preserves pending state and the sync report when navigating away mid-sync and back", async () => {
    const pending = deferred<SyncReport>();
    syncMock.mockReturnValue(pending.promise);

    renderWithClient(<App />);

    const syncNow = await screen.findByRole("button", { name: /Sync now/ });
    fireEvent.click(syncNow);
    expect(
      await screen.findByRole("button", { name: /Syncing/ }),
    ).toBeDisabled();

    // Navigate away mid-sync and back: the button must still be
    // pending (state lives in App, not the unmounted dashboard).
    fireEvent.click(screen.getByRole("button", { name: /Watchlist/ }));
    expect(await screen.findByText("Add watched asset")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Dashboard" }));
    expect(
      await screen.findByRole("button", { name: /Syncing/ }),
    ).toBeDisabled();

    // Completion while back on the dashboard shows the report…
    await act(async () => {
      pending.resolve(REPORT);
    });
    expect(await screen.findByText("Sync completed")).toBeInTheDocument();

    // …and it survives another round-trip to Watchlist and back.
    fireEvent.click(screen.getByRole("button", { name: /Watchlist/ }));
    await screen.findByText("Add watched asset");
    fireEvent.click(screen.getByRole("button", { name: "Dashboard" }));
    await waitFor(() =>
      expect(screen.getByText("Sync completed")).toBeInTheDocument(),
    );
  });
});
