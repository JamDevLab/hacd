import type { Card } from "../types";

const DEFAULT_PRESETS = [20, 50, 100];

/** Quick positions (percent open) next to the slider: the card's own list, else 20/50/100. */
export const presetsOf = (card: Card) => (card.presets?.length ? card.presets : DEFAULT_PRESETS);
