# Design rules (main window)

Values live only in `src/lib/theme.css` (tokens) and `src/lib/base.css` (shared element styles). Components use `var(--...)`, never color literals.

- Colors: `--bg` window, `--sidebar`, `--surface` (cards, active nav item), `--fg`, `--muted`, `--border`, `--ok`, `--warn`, `--err`.
  Light and dark come from `prefers-color-scheme`; the OS decides.
- Accent: `--accent` with text `--on-accent`. Light: white on `#0a6fa8` (5.4:1). Dark: dark text on `#4fc3f7`. Check every new text pair for WCAG AA (4.5:1).
- `--brand` (`#18bcf2`) is the app icon tile. Too light for text or buttons, so decorative use only.
- Spacing: 4 px grid, `--space-1` to `--space-6`. Radii: `--radius-control` 4 px, `--radius-card` 8 px.
- Font: `--font-family` (Segoe UI Variable, Segoe UI, system-ui). Sizes `--font-sm` 12, `--font-md` 14, `--font-lg` 16, `--font-xl` 20 (page title, semibold).
- Targets: nav rows 40 px, buttons and inputs 36 px (never below 32 px).
- Icons: Material Design Icons via `@mdi/js`, rendered by `Icon.svelte` (currentColor, hidden from screen readers unless `label` is set). App icon: `docs/icon.svg`.
- Layout: sidebar 216 px plus content. Active nav item: raised `--surface` with a 3 px `--accent` bar, plus `aria-current="page"`.
- Focus: visible 2 px `--accent` ring on everything focusable (`:focus-visible`). Every input has a label.
- Texts: only through `src/lib/i18n.ts` (DE and EN).
