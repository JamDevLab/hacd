<script lang="ts">
  // One saved service call; Rust looks it up by card id and checks it against the allowlist.
  import Icon from "../Icon.svelte";
  import { domainIcon } from "../domainIcons";
  import { cardName, iconOf, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();
</script>

<button type="button" class="pcard" onclick={() => act("run")}>
  <Icon path={iconOf(card, domainIcon(entity.domain))} size={24} />
  <span class="name">{cardName(card, entity)}</span>
</button>
