<script lang="ts">
  // One saved service call or the Assist box; Rust looks the card up by its id and checks the call against the allowlist.
  import { mdiCommentProcessingOutline } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { domainIcon } from "../domainIcons";
  import { cardName, iconOf, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();
</script>

<button type="button" class="pcard" onclick={() => act("run")}>
  <Icon path={iconOf(card, card.type === "assist" ? mdiCommentProcessingOutline : domainIcon(entity.domain))} size={24} />
  <span class="name">{cardName(card, entity)}</span>
</button>
