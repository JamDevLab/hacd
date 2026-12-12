<script lang="ts">
  import PanelCard from "./PanelCard.svelte";
  import PersonMapCard from "./PersonMapCard.svelte";
  import PopupStyleCard from "./PopupStyleCard.svelte";
  import { t } from "./i18n";
</script>

<h1>{t.quickPanel}</h1>
<PanelCard />
<PersonMapCard />
<PopupStyleCard popup="flyout" />
