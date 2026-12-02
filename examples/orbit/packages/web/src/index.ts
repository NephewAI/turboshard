import { describeCountdown, toSlug } from "@orbit/core";

/** The launch page's HTML for `name`, `days` before launch. */
export function renderLaunchPage(name: string, days: number): string {
  return `<!doctype html><title>${name}</title><main id="${toSlug(name)}"><h1>${name}</h1><p>${describeCountdown(days)}</p></main>`;
}
