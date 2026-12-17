import { useState } from "react";
import { ThemeToggle } from "../components/ThemeToggle";
import { BrandMark } from "../components/ui";
import { AssetDetailView } from "../modules/vuln-watch/AssetDetail";
import { DashboardView } from "../modules/vuln-watch/Dashboard";
import { WatchlistView } from "../modules/vuln-watch/Watchlist";
import { useVulnWatch } from "../modules/vuln-watch/useVulnWatch";

/**
 * App shell: persistent top bar + view switching by state (no router library).
 * VW-14: asset detail carries only the asset ID, not a click-time
 * snapshot — AssetDetailView reads the current asset from the
 * ["assets"] query cache.
 */
type View =
  | { kind: "dashboard" }
  | { kind: "watchlist" }
  | { kind: "assetDetail"; assetId: number };

export default function App() {
  const { assetCount, dashboardProps } = useVulnWatch();
  const [view, setView] = useState<View>({ kind: "dashboard" });
  const navButtonClass = (active: boolean) =>
    active
      ? "inline-flex h-8 flex-1 items-center justify-center gap-2 rounded-md sm:flex-none bg-raised px-3 text-sm font-medium text-ink shadow-sm ring-1 ring-border"
      : "inline-flex h-8 flex-1 items-center justify-center gap-2 rounded-md sm:flex-none px-3 text-sm font-medium text-muted transition-colors hover:bg-subtle hover:text-ink";

  return (
    <div className="min-h-screen bg-page font-sans text-ink">
      <header className="sticky top-0 z-20 border-b border-border bg-surface">
        <div className="mx-auto flex max-w-[1280px] flex-wrap items-center justify-between gap-3 px-4 py-3 sm:px-6 lg:px-8">
          <div className="flex items-center gap-2.5 sm:gap-3">
            <BrandMark />
            <h1 className="font-display text-[15px] font-bold uppercase tracking-[0.14em] text-ink">
              Hexmoat
            </h1>
            <span className="border-l border-border-strong pl-2.5 text-sm font-medium text-ink sm:pl-3">
              Vuln Watch
            </span>
            <span className="hidden font-mono text-[11px] tracking-wide text-muted md:inline-block">
              OSV · CISA KEV
            </span>
          </div>

          <div className="flex w-full items-center gap-2 sm:w-auto">
            <nav
              className="inline-flex flex-1 items-center gap-0.5 rounded-lg border border-border bg-subtle p-1 sm:flex-none"
              aria-label="Vuln Watch views"
            >
              <button
                type="button"
                aria-pressed={view.kind === "dashboard"}
                onClick={() => setView({ kind: "dashboard" })}
                className={navButtonClass(view.kind === "dashboard")}
              >
                Dashboard
              </button>
              <button
                type="button"
                aria-pressed={view.kind !== "dashboard"}
                onClick={() => setView({ kind: "watchlist" })}
                className={navButtonClass(view.kind !== "dashboard")}
              >
                <span>Watchlist</span>
                {assetCount !== undefined && (
                  <span className="rounded bg-subtle px-1.5 py-0.5 font-mono text-[11px] tabular-nums text-muted ring-1 ring-inset ring-border">
                    {assetCount}
                  </span>
                )}
              </button>
            </nav>
            <ThemeToggle />
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-[1280px] px-4 py-6 sm:px-6 lg:px-8">
        {view.kind === "dashboard" && <DashboardView {...dashboardProps} />}
        {view.kind === "watchlist" && (
          <WatchlistView
            onViewAsset={(asset) =>
              setView({ kind: "assetDetail", assetId: asset.id })
            }
          />
        )}
        {view.kind === "assetDetail" && (
          <AssetDetailView
            assetId={view.assetId}
            onBack={() => setView({ kind: "watchlist" })}
            onGoToDashboard={() => setView({ kind: "dashboard" })}
          />
        )}
      </main>
    </div>
  );
}
