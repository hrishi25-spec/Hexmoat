/* Shared visual primitives. Color comes only from the semantic tokens in
   index.css (Tailwind v4 @theme) — never raw palette classes here, so
   light/dark stay consistent. Meaning is always carried by text. */

/* Official Hexmoat "Keep" symbol: outer hexagonal curtain, empty
   courtyard and the east-facing copper gate. Geometry is copied
   verbatim from the brand kit (tokens.json / marks.tsx); do not
   redraw, rotate or recolour the gate. Decorative here because the
   adjacent heading carries the Hexmoat name. */
export function BrandMark() {
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      viewBox="0 0 100 100"
      className="h-8 w-8 shrink-0 text-ink"
    >
      <rect x="65.59" y="44" width="22.52" height="12" className="fill-gate" />
      <path
        fill="currentColor"
        fillRule="evenodd"
        d="M50 6L88.11 28L88.11 72L50 94L11.89 72L11.89 28Z M50 32L34.41 41L34.41 59L50 68L65.59 59L65.59 56L110 56L110 44L65.59 44L65.59 41Z"
      />
    </svg>
  );
}

export function ErrorBanner({
  message,
  onRetry,
  onDismiss,
}: {
  message: string;
  onRetry?: () => void;
  onDismiss?: () => void;
}) {
  return (
    <div
      role="alert"
      className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-danger-border bg-danger-bg px-4 py-3 text-sm text-danger"
    >
      <p className="font-medium">{message}</p>
      {(onDismiss || onRetry) && (
        <div className="flex items-center gap-2">
          {onDismiss && (
            <button
              type="button"
              className="rounded-md border border-transparent px-2 py-1 text-xs font-medium text-danger transition-colors hover:border-danger-border hover:bg-surface"
              onClick={onDismiss}
            >
              Dismiss
            </button>
          )}
          {onRetry && (
            <button
              type="button"
              className="rounded-md border border-danger-border bg-surface px-3 py-1 text-xs font-semibold text-danger transition-colors hover:bg-danger-bg"
              onClick={onRetry}
            >
              Retry
            </button>
          )}
        </div>
      )}
    </div>
  );
}

export function LoadingState({ label }: { label: string }) {
  return (
    <div
      role="status"
      className="overflow-hidden rounded-lg border border-border bg-surface p-4"
    >
      <span className="sr-only">{label}</span>
      <div aria-hidden="true" className="space-y-3 motion-reduce:animate-none">
        <div className="h-3.5 w-40 animate-pulse rounded bg-subtle motion-reduce:animate-none" />
        {[0, 1, 2].map((row) => (
          <div key={row} className="flex items-center gap-3">
            <div className="h-3.5 w-48 animate-pulse rounded bg-subtle motion-reduce:animate-none" />
            <div className="h-3.5 flex-1 animate-pulse rounded bg-subtle motion-reduce:animate-none" />
            <div className="hidden h-3.5 w-20 animate-pulse rounded bg-subtle motion-reduce:animate-none sm:block" />
          </div>
        ))}
      </div>
    </div>
  );
}

export function SyncIcon({ spinning = false }: { spinning?: boolean }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 16 16"
      fill="none"
      className={`h-3.5 w-3.5 shrink-0 ${spinning ? "animate-spin motion-reduce:animate-none" : ""}`}
    >
      <path
        d="M13.5 8A5.5 5.5 0 0 1 4.1 11.9M2.5 8A5.5 5.5 0 0 1 11.9 4.1M11.9 1.75V4.3H9.35M4.1 14.25V11.7H6.65"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function SearchIcon({ className = "h-4 w-4 shrink-0 text-muted" }: { className?: string }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 16 16"
      fill="none"
      className={className}
    >
      <circle cx="7" cy="7" r="4.5" stroke="currentColor" strokeWidth="1.5" />
      <path
        d="M10.5 10.5L13.75 13.75"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function ChevronIcon({ expanded }: { expanded: boolean }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 16 16"
      fill="none"
      className={`h-4 w-4 shrink-0 transition-transform duration-150 motion-reduce:transition-none ${expanded ? "rotate-90" : ""}`}
    >
      <path
        d="M6 3.75L10.25 8L6 12.25"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function ArrowLeftIcon() {
  return (
    <svg aria-hidden="true" viewBox="0 0 16 16" fill="none" className="h-3.5 w-3.5 shrink-0">
      <path
        d="M13.5 8H3M6.75 3.75L2.5 8l4.25 4.25"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function ExternalLinkIcon() {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 12 12"
      fill="none"
      className="h-3 w-3 shrink-0 opacity-70"
    >
      <path
        d="M4.5 2.5H2.5V9.5H9.5V7.5M7 2.5H9.5V5M9.5 2.5L5.25 6.75"
        stroke="currentColor"
        strokeWidth="1.25"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function ShieldCheckIcon({ className = "h-10 w-10 text-success" }: { className?: string }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      fill="none"
      className={className}
    >
      <path
        d="M12 3L19 6V11.5C19 16.1 16 20 12 21.2C8 20 5 16.1 5 11.5V6L12 3Z"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinejoin="round"
      />
      <path
        d="M9 12.2L11 14.2L15.2 10"
        stroke="currentColor"
        strokeWidth="1.75"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
