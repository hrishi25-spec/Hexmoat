import { StrictMode } from "react";
import type { ReactNode } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ApiError } from "../lib/http";

// One QueryClient for the app's lifetime (created once, outside any
// component, so re-renders never recreate the cache). F-09: 4xx errors
// (400/404/409…) are final — surface them immediately instead of the
// default 3 exponential-backoff retries (~7s of spinner); other
// failures (network/5xx) retry once.
const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: (failureCount, error) => {
        if (error instanceof ApiError && error.status >= 400 && error.status < 500) {
          return false;
        }
        return failureCount < 1;
      },
    },
  },
});

export function AppProviders({ children }: { children: ReactNode }) {
  return (
    <StrictMode>
      <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
    </StrictMode>
  );
}
