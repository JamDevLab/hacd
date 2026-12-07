<script lang="ts">
  // Renders one Material Design Icons path (import it from "@mdi/js"). Hidden from screen readers unless a label is given.
  let { path, size = 20, label }: { path: string; size?: number; label?: string } = $props();
</script>

<svg
  viewBox="0 0 24 24"
  width={size}
  height={size}
  fill="currentColor"
  aria-hidden={label ? undefined : "true"}
  aria-label={label}
  role={label ? "img" : undefined}
>
  <path d={path} />
</svg>
