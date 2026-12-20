/** One press of the dimmer or brighter button, kept within 0..1 and to whole percent. */
export function nudge(level: number, delta: number): number {
  return Math.round(Math.min(1, Math.max(0, level + delta)) * 100) / 100;
}
