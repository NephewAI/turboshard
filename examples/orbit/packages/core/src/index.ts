/** A launch's URL slug: lowercase words joined by hyphens. */
export function toSlug(name: string): string {
  return name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
}

/** The countdown line a launch page shows. */
export function describeCountdown(days: number): string {
  return days === 0 ? "Launching today" : `Launching in ${days} day${days === 1 ? "" : "s"}`;
}
