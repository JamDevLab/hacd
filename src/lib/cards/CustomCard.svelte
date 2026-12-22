<script lang="ts">
  // One saved service call, the Assist box or an own PC command; Rust looks the card up by its id and checks what it may start.
  import { mdiCommentProcessingOutline, mdiConsole } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { domainIcon } from "../domainIcons";
  import { cardName, iconOf, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  const LOCAL: Partial<Record<Card["type"], string>> = { assist: mdiCommentProcessingOutline, command: mdiConsole };
  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();
</script>

<button type="button" class="pcard" onclick={() => act("run")}>
  <Icon path={iconOf(card, LOCAL[card.type] ?? domainIcon(entity.domain))} size={24} />
  <span class="name">{cardName(card, entity)}</span>
</button>
