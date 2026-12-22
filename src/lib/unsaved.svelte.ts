// Pages with a Save button register here, so leaving the page or closing the window can ask first.
import { onMount } from "svelte";
import { SvelteSet } from "svelte/reactivity";

type Guard = { readonly dirty: boolean; save: () => Promise<boolean> };
const guards = new SvelteSet<Guard>();

export const unsavedGuards = () => [...guards].filter((g) => g.dirty);

/** Call `mark` after loading and after saving: the value at that time counts as saved. */
export function guardUnsaved(value: () => unknown, save: () => Promise<boolean>) {
  let clean = $state("");
  const now = $derived(JSON.stringify(value()));
  const guard = {
    get dirty() {
      return clean !== "" && now !== clean;
    },
    save,
    mark: () => void (clean = JSON.stringify(value())),
  };
  onMount(() => {
    guards.add(guard);
    return () => void guards.delete(guard);
  });
  return guard;
}
