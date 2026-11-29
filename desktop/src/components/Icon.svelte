<script lang="ts">
  import { isIOS } from "../lib/platform.ts";

  let { name, fill = false, size = 24, class: cls = "" }: { name: string; fill?: boolean; size?: number; class?: string } = $props();

  // Su iPhone alcune icone hanno la forma tipica di iOS (freccia indietro, menu orizzontale).
  const IOS: Record<string, string> = { arrow_back: "arrow_back_ios_new", more_vert: "more_horiz", keyboard_arrow_down: "keyboard_arrow_down" };
  const shown = $derived(isIOS ? (IOS[name] ?? name) : name);
</script>

<span class="ms {cls}" class:fill style:font-size="{size}px" aria-hidden="true">{shown}</span>
