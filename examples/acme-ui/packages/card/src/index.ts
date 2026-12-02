import { renderButton } from "@acme/button";
import { colors, spacing } from "@acme/tokens";

/** A card's HTML, with one action button under the body. */
export function renderCard(title: string, body: string, action: string): string {
  const style = `background:${colors.surface};padding:${spacing(4)}`;
  return `<section style="${style}"><h2>${title}</h2><p>${body}</p>${renderButton(action)}</section>`;
}
