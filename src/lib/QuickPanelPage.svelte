<script lang="ts">
  import PanelCard from "./PanelCard.svelte";
  import PopupStyleCard from "./PopupStyleCard.svelte";
  import { t } from "./i18n";
</script>

<h1>{t.quickPanel}</h1>
<PanelCard />
<PopupStyleCard popup="flyout" />
