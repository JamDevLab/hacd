import { mdiBellOutline, mdiFan, mdiHomeOutline, mdiLightbulbOutline, mdiLockOutline, mdiPlay, mdiPower, mdiStarOutline } from "@mdi/js";

/** Icons a custom card can use; the card stores only the key (checked by Rust). */
export const customIcons: Record<string, string> = {
  power: mdiPower,
  lightbulb: mdiLightbulbOutline,
  play: mdiPlay,
  home: mdiHomeOutline,
  bell: mdiBellOutline,
  lock: mdiLockOutline,
  star: mdiStarOutline,
  fan: mdiFan,
};
