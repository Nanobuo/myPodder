<script lang="ts">
  import { t, type StringKey } from "../lib/i18n.ts";
  import { queueCount } from "../lib/live.svelte.ts";
  import { player } from "../lib/player.svelte.ts";
  import { nav, type Route } from "../lib/store.svelte.ts";
  import CountBadge from "./CountBadge.svelte";
  import Icon from "./Icon.svelte";

  // Barra delle schede in basso, come nelle app iOS. Statistiche e cronologia sono in "Altro".
  const tabs: { route: Route["name"]; icon: string; label: StringKey }[] = [
    { route: "library", icon: "video_library", label: "nav_library" },
    { route: "search", icon: "search", label: "nav_search" },
    { route: "queue", icon: "queue_music", label: "nav_queue" },
    { route: "downloads", icon: "download", label: "nav_downloads" },
    { route: "settings", icon: "more_horiz", label: "nav_more" },
  ];
</script>

<nav class="tabbar">
  {#each tabs as tab (tab.route)}
    {@const active = nav.section === tab.route}
    <button class="tab" class:active onclick={() => nav.navigate({ name: tab.route } as Route)} aria-label={t(tab.label)}>
      <span class="icon">
        <Icon name={tab.icon} fill={active} size={26} />
        {#if tab.route === "queue"}<CountBadge count={queueCount(player.current?.id)} />{/if}
      </span>
      <span class="label">{t(tab.label)}</span>
    </button>
  {/each}
</nav>

<style>
  .tabbar {
    grid-area: tabbar;
    display: flex;
    padding: 4px 0 max(env(safe-area-inset-bottom), 6px);
    background: var(--ios-bar);
    backdrop-filter: saturate(180%) blur(20px);
    -webkit-backdrop-filter: saturate(180%) blur(20px);
    border-top: 0.5px solid var(--md-outline-variant);
    z-index: 40;
  }
  .tab {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    padding: 2px 0;
    border: none;
    background: none;
    color: #8e8e93;
    cursor: pointer;
  }
  .tab.active {
    color: var(--md-primary);
  }
  .icon {
    position: relative;
    display: inline-flex;
    height: 28px;
    align-items: center;
  }
  .label {
    font-size: 10px;
    line-height: 12px;
    font-weight: 500;
    letter-spacing: 0.1px;
  }
</style>
