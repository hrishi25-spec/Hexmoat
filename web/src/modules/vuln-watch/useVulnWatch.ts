import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ApiError, errorMessage } from "../../lib/http";
import { listAssets, sync } from "./api";
import type { SyncReport } from "./api";

// Called once by the persistent shell so navigation preserves in-flight syncs.
export function useVulnWatch() {
  const queryClient = useQueryClient();
  const assetsQuery = useQuery({
    queryKey: ["assets"],
    queryFn: ({ signal }) => listAssets(signal),
  });
  const assetCount = assetsQuery.data?.length;

  // F-04: sync state lives in the shell, not in DashboardView, so
  // switching tabs mid-sync no longer unmounts (and loses) the
  // pending spinner, the report, and the error/info banners.
  const [lastReport, setLastReport] = useState<SyncReport | null>(null);
  const [syncInfo, setSyncInfo] = useState<string | null>(null);
  const [syncError, setSyncError] = useState<string | null>(null);

  const syncMutation = useMutation({
    mutationFn: sync,
    onSuccess: (report) => {
      setLastReport(report);
      setSyncInfo(null);
      setSyncError(null);
      void queryClient.invalidateQueries({ queryKey: ["matches"] });
      void queryClient.invalidateQueries({ queryKey: ["assets"] });
    },
    onError: (err) => {
      // VW-13: failed/409 sync must clear any prior sync report.
      setLastReport(null);
      if (err instanceof ApiError && err.status === 409) {
        setSyncInfo("A sync is already running.");
        setSyncError(null);
      } else {
        setSyncError(errorMessage(err));
        setSyncInfo(null);
      }
    },
  });

  function handleSync() {
    setSyncInfo(null);
    setSyncError(null);
    // VW-13: previous report is stale as soon as a new sync begins.
    setLastReport(null);
    syncMutation.mutate();
  }

  return {
    assetCount,
    dashboardProps: {
      syncPending: syncMutation.isPending,
      syncInfo,
      syncError,
      lastReport,
      onSync: handleSync,
      onDismissReport: () => setLastReport(null),
    },
  };
}
