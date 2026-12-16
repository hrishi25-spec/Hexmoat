import { Fragment } from "react";
import type { Ecosystem, MatchStatus, Priority } from "./api";

const PRIORITY_BADGE_CLASSES: Record<Priority, string> = {
  Critical: "bg-critical-bg text-critical-text border-critical-border",
  High: "bg-high-bg text-high-text border-high-border",
  UpdateNow: "bg-update-bg text-update-text border-update-border",
  Low: "bg-low-bg text-low-text border-low-border",
};

const PRIORITY_DOT_CLASSES: Record<Priority, string> = {
  Critical: "bg-white",
  High: "bg-high-text",
  UpdateNow: "bg-update-text",
  Low: "bg-low-text",
};

/* Status is quieter than priority: neutral chip, colored dot only. */
const STATUS_DOT_CLASSES: Record<MatchStatus, string> = {
  new: "bg-accent-solid",
  acknowledged: "bg-update-text",
  ignored: "bg-muted",
  fixed: "bg-success",
};

function formatPriorityLabel(priority: Priority): string {
  switch (priority) {
    case "UpdateNow":
      return "Update Now";
    default:
      return priority;
  }
}

function formatStatusLabel(status: MatchStatus): string {
  switch (status) {
    case "new":
      return "New";
    case "acknowledged":
      return "Acknowledged";
    case "ignored":
      return "Ignored";
    case "fixed":
      return "Fixed";
  }
}

export function PriorityBadge({ priority }: { priority: Priority }) {
  return (
    <span
      className={`inline-flex items-center gap-1.5 whitespace-nowrap rounded px-2 py-0.5 text-xs font-semibold border ${PRIORITY_BADGE_CLASSES[priority]}`}
    >
      <span
        aria-hidden="true"
        className={`h-1.5 w-1.5 rounded-full ${PRIORITY_DOT_CLASSES[priority]}`}
      />
      {formatPriorityLabel(priority)}
    </span>
  );
}

export function StatusBadge({ status }: { status: MatchStatus }) {
  return (
    <span className="inline-flex items-center gap-1.5 whitespace-nowrap rounded border border-border bg-subtle px-2 py-0.5 text-xs font-medium text-ink">
      <span
        aria-hidden="true"
        className={`h-1.5 w-1.5 rounded-full ${STATUS_DOT_CLASSES[status]}`}
      />
      {formatStatusLabel(status)}
    </span>
  );
}

export function EcosystemBadge({ ecosystem }: { ecosystem: Ecosystem }) {
  return (
    <span className="inline-flex items-center whitespace-nowrap rounded border border-border bg-subtle px-1.5 py-0.5 font-mono text-[11px] font-medium text-ink">
      {ecosystem}
    </span>
  );
}

/**
 * Render plain advisory summary text with inline `code` backtick spans
 * highlighted as monospace chips — pure React nodes, zero raw HTML.
 */
export function SummaryText({ text }: { text: string }) {
  if (!text) return <span>—</span>;
  const parts = text.split(/(`[^`]+`)/g);
  return (
    <>
      {parts.map((part, index) => {
        if (part.length >= 2 && part.startsWith("`") && part.endsWith("`")) {
          return (
            <code
              key={index}
              className="mx-0.5 rounded border border-border bg-subtle px-1 py-0.5 font-mono text-[0.82em] text-ink"
            >
              {part.slice(1, -1)}
            </code>
          );
        }
        return <Fragment key={index}>{part}</Fragment>;
      })}
    </>
  );
}
