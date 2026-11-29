<script lang="ts">
  import { ripple } from "./lib/motion.ts";
  import { onMount, untrack } from "svelte";
  import { app } from "./lib/app.svelte.ts";
  import { t, type StringKey } from "./lib/i18n.ts";
  import { queueCount, reloadQueueIds } from "./lib/live.svelte.ts";
  import { sync } from "./lib/sync.svelte.ts";
  import CountBadge from "./components/CountBadge.svelte";
  import { player } from "./lib/player.svelte.ts";
  import { settings } from "./lib/settings.svelte.ts";
  import { nav, versions, type Route } from "./lib/store.svelte.ts";
  import { applyScheme, coverSeed, systemDark } from "./lib/theme.svelte.ts";
  import Icon from "./components/Icon.svelte";
  import Snackbar from "./components/Snackbar.svelte";
  import Spinner from "./components/Spinner.svelte";
  import UpdateDialog from "./components/UpdateDialog.svelte";
  import Wordmark from "./components/Wordmark.svelte";
  import PlayerBar from "./player/PlayerBar.svelte";
  import MiniPlayer from "./player/MiniPlayer.svelte";
  import TabBar from "./components/TabBar.svelte";
  import { isIOS } from "./lib/platform.ts";
  import PlayerView from "./player/PlayerView.svelte";
  import Library from "./screens/Library.svelte";
  import Search from "./screens/Search.svelte";
  import Queue from "./screens/Queue.svelte";
  import Downloads from "./screens/Downloads.svelte";
  import Stats from "./screens/Stats.svelte";
  import History from "./screens/History.svelte";
  import Settings from "./screens/Settings.svelte";
  import Podcast from "./screens/Podcast.svelte";
  import Episode from "./screens/Episode.svelte";
  import Preview from "./screens/Preview.svelte";
  import Onboarding from "./screens/Onboarding.svelte";

  onMount(() => {
    void app.start();
  });

  // Tema: chiaro/scuro e colore d'accento (eventualmente dalla copertina in ascolto).
  const dark = $derived(settings.theme === "dark" || (settings.theme === "system" && systemDark.value));
  let seed = $state<number | null>(null);
  // Nuove pubblicità riconosciute (analisi finita): il player aggiorna le sue.
  $effect(() => {
    void versions.ads;
    untrack(() => void player.refreshAds());
  });
  $effect(() => {
    const url = settings.coverColors ? (player.current?.podcastImage ?? player.current?.imageUrl ?? null) : null;
    let cancelled = false;
    void coverSeed(url).then((s) => {
      if (!cancelled) seed = s;
    });
    return () => (cancelled = true);
  });
  $effect(() => applyScheme(seed, dark));

  $effect(() => {
    void versions.queue;
    void versions.podcasts;
    void reloadQueueIds();
  });

  // Una modifica della coda va subito sugli altri dispositivi (non solo al prossimo ritorno sulla
  // finestra o alla prossima pausa).
  let queueSeen = -1;
  $effect(() => {
    const v = versions.queue;
    if (queueSeen >= 0 && v !== queueSeen) sync.requestSync();
    queueSeen = v;
  });

  const items: { route: Route["name"]; icon: string; label: StringKey }[] = [
    { route: "library", icon: "video_library", label: "nav_library" },
    { route: "search", icon: "search", label: "nav_search" },
    { route: "queue", icon: "queue_music", label: "nav_queue" },
    { route: "downloads", icon: "download", label: "nav_downloads" },
    { route: "stats", icon: "bar_chart", label: "nav_stats" },
    { route: "history", icon: "history", label: "nav_history" },
  ];

  function isTyping(e: KeyboardEvent) {
    const el = e.target as HTMLElement | null;
    return !!el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.isContentEditable);
  }

  function onkeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
      e.preventDefault();
      nav.navigate({ name: "search", focus: Date.now() });
      return;
    }
    if (e.altKey && e.key === "ArrowLeft") {
      nav.back();
      return;
    }
    if (isTyping(e) || e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.key === " ") {
      e.preventDefault();
      player.togglePlayPause();
    } else if (e.key === "ArrowLeft") {
      player.skipBack();
    } else if (e.key === "ArrowRight") {
      player.skipForward();
    } else if (e.key === "Escape") {
      // Menu, finestre e popup si chiudono da soli con Escape: niente "indietro" in quel caso.
      if (!document.querySelector(".menu, .popup, .scrim")) nav.back();
    }
  }

  // iPhone: scorrendo dal bordo sinistro si torna indietro; nel player, scorrendo verso il basso
  // dalla parte alta lo si chiude.
  let touch: { x: number; y: number; edge: boolean; top: boolean } | null = null;
  function ontouchstart(e: TouchEvent) {
    if (!isIOS || e.touches.length !== 1) return;
    const t0 = e.touches[0];
    touch = { x: t0.clientX, y: t0.clientY, edge: t0.clientX < 24, top: nav.playerOpen && t0.clientY < window.innerHeight * 0.45 };
  }
  function ontouchend(e: TouchEvent) {
    if (!touch) return;
    const t1 = e.changedTouches[0];
    const dx = t1.clientX - touch.x;
    const dy = t1.clientY - touch.y;
    if (touch.edge && dx > 80 && Math.abs(dy) < 60) nav.back();
    else if (touch.top && dy > 120 && Math.abs(dx) < 80) nav.playerOpen = false;
    touch = null;
  }

  // Tasto "indietro" del mouse.
  function onmouseup(e: MouseEvent) {
    if (e.button === 3) {
      e.preventDefault();
      nav.back();
    }
  }
</script>

<svelte:window {onkeydown} {onmouseup} {ontouchstart} {ontouchend} />

{#if !app.ready}
  <div class="splash"><Spinner size={48} /></div>
{:else if app.needsOnboarding}
  <Onboarding />
{:else}
  <div class="shell" class:phone={isIOS}>
    {#if !isIOS}
    <nav class="rail">
      <div class="logo"><Wordmark height={19} /></div>
      {#each items as item (item.route)}
        {@const active = nav.section === item.route}
        <button use:ripple={{ target: ".indicator" }} class="rail-item" class:active onclick={() => nav.navigate({ name: item.route } as Route)} title={t(item.label)}>
          <span class="indicator">
            <span class="badged">
              <Icon name={item.icon} fill={active} />
              {#if item.route === "queue"}<CountBadge count={queueCount(player.current?.id)} />{/if}
            </span>
          </span>
          <span class="label-medium">{t(item.label)}</span>
        </button>
      {/each}
      <div class="spacer"></div>
      <button use:ripple={{ target: ".indicator" }} class="rail-item" class:active={nav.section === "settings"} onclick={() => nav.navigate({ name: "settings" })} title={t("settings")}>
        <span class="indicator"><Icon name="settings" fill={nav.section === "settings"} /></span>
        <span class="label-medium">{t("settings")}</span>
      </button>
    </nav>
    {/if}

    <main class="content">
      {#key nav.stack.length + ":" + JSON.stringify(nav.current)}
        <div class="page {nav.direction}">
          {#if nav.current.name === "library"}<Library />
          {:else if nav.current.name === "search"}<Search focus={nav.current.focus} />
          {:else if nav.current.name === "queue"}<Queue />
          {:else if nav.current.name === "downloads"}<Downloads />
          {:else if nav.current.name === "stats"}<Stats />
          {:else if nav.current.name === "history"}<History />
          {:else if nav.current.name === "settings"}<Settings />
          {:else if nav.current.name === "podcast"}<Podcast id={nav.current.id} />
          {:else if nav.current.name === "episode"}<Episode id={nav.current.id} />
          {:else if nav.current.name === "preview"}<Preview feedUrl={nav.current.feedUrl} title={nav.current.title} image={nav.current.image} />
          {/if}
        </div>
      {/key}
      {#if nav.playerOpen && player.current}
        <PlayerView />
      {/if}
    </main>

    {#if isIOS}
      <MiniPlayer />
      <TabBar />
    {:else}
      <PlayerBar />
    {/if}
  </div>
{/if}

<Snackbar />
<UpdateDialog />

<style>
  .splash {
    height: 100%;
    display: grid;
    place-items: center;
  }
  .shell {
    height: 100%;
    display: grid;
    grid-template-columns: 112px 1fr;
    grid-template-rows: 1fr auto;
    grid-template-areas: "rail content" "player player";
  }
  /* iPhone: contenuto a tutta larghezza, mini-player e barra delle schede in basso. */
  .shell.phone {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: 1fr auto auto;
    grid-template-areas: "content" "player" "tabbar";
  }
  .shell.phone .content {
    border-radius: 0;
  }
  .rail {
    grid-area: rail;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 16px 0 16px;
    background: var(--md-surface);
    overflow-y: auto;
  }
  .logo {
    padding: 0 14px;
    margin-bottom: 20px;
    color: var(--md-on-surface);
  }
  .rail-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    width: 80px;
    padding: 4px 0 8px;
    border: none;
    background: none;
    color: var(--md-on-surface-variant);
    cursor: pointer;
  }
  .indicator {
    display: grid;
    place-items: center;
    width: 56px;
    height: 32px;
    border-radius: 16px;
    position: relative;
    transition: background-color 0.2s;
  }
  .badged {
    position: relative;
    display: inline-flex;
  }
  .rail-item:hover .indicator {
    background: color-mix(in srgb, var(--md-on-surface) 8%, transparent);
  }
  .rail-item.active {
    color: var(--md-on-surface);
  }
  .rail-item.active .indicator {
    background: var(--md-secondary-container);
    color: var(--md-on-secondary-container);
    animation: pill 0.35s cubic-bezier(0.2, 0, 0, 1);
  }
  .rail-item :global(.ms) {
    transition: transform 0.2s cubic-bezier(0.2, 0, 0, 1);
  }
  .rail-item:active :global(.ms) {
    transform: scale(0.88);
  }
  @keyframes pill {
    from {
      transform: scaleX(0.4);
      opacity: 0.4;
    }
  }
  .spacer {
    flex: 1;
  }
  .content {
    grid-area: content;
    position: relative;
    min-width: 0;
    min-height: 0;
    background: var(--md-surface);
    border-top-left-radius: 24px;
    overflow: hidden;
  }
  .page {
    height: 100%;
    animation: enter 0.32s cubic-bezier(0.2, 0, 0, 1);
    --from-x: 0px;
    --from-y: 12px;
  }
  .page.forward {
    --from-x: 40px;
    --from-y: 0px;
  }
  .page.back {
    --from-x: -40px;
    --from-y: 0px;
  }
  @keyframes enter {
    from {
      opacity: 0;
      transform: translate(var(--from-x), var(--from-y));
    }
  }
</style>
