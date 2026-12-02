export const colors = { primary: "#4f46e5", danger: "#dc2626", surface: "#ffffff" } as const;

export type ColorName = keyof typeof colors;

/** The pixel size of `steps` units on the 4px grid. */
export function spacing(steps: number): string {
  return `${steps * 4}px`;
}
