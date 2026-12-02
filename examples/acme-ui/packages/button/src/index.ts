import { type ColorName, colors, spacing } from "@acme/tokens";

/** A button's HTML, filled with the color of `variant`. */
export function renderButton(label: string, variant: ColorName = "primary"): string {
  const style = `background:${colors[variant]};padding:${spacing(2)}`;
  return `<button style="${style}">${label}</button>`;
}
