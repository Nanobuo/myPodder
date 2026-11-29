<script lang="ts">
  import Cover from "../components/Cover.svelte";
  import Icon from "../components/Icon.svelte";
  import Marquee from "../components/Marquee.svelte";
  import SkipAdButton from "../components/SkipAdButton.svelte";
  import Spinner from "../components/Spinner.svelte";
  import { t } from "../lib/i18n.ts";
  import { player } from "../lib/player.svelte.ts";
  import { settings } from "../lib/settings.svelte.ts";
  import { nav } from "../lib/store.svelte.ts";

  // Mini-player di iPhone: una scheda sopra la barra delle schede, come in Musica e Podcast.
  const item = $derived(player.current);
  const progress = $derived(player.duration > 0 ? Math.min(1, player.position / player.duration) : 0);
</script>

{#if item && !nav.playerOpen}
  <div class="mini-wrap">
    <div class="skip-ad"><SkipAdButton /></div>
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="mini" onclick={() => (nav.playerOpen = true)}>
      <Cover src={player.artwork} size={40} radius={8} />
      <div class="text">
        <Marquee class="title" text={item.title} />
        <div class="sub">{item.podcastTitle}</div>
      </div>
      <button
        class="ctl"
        aria-label={player.isPlaying ? t("pause") : t("play")}
        onclick={(e) => {
          e.stopPropagation();
          player.togglePlayPause();
        }}
      >
        {#if player.isBuffering && player.isPlaying}<Spinner size={22} />{:else}<Icon name={player.isPlaying ? "pause" : "play_arrow"} fill size={30} />{/if}
      </button>
      <button
        class="ctl"
        aria-label={t("skip_forward_seconds", settings.skipForwardSec)}
        onclick={(e) => {
          e.stopPropagation();
          player.skipForward();
        }}
      >
        <Icon name="forward_{[5, 10, 30].includes(settings.skipForwardSec) ? settings.skipForwardSec : 30}" size={26} />
      </button>
      <div class="progress" style:width="{progress * 100}%"></div>
    </div>
  </div>
{/if}

<style>
  .mini-wrap {
    grid-area: player;
    min-width: 0;
    position: relative;
    padding: 0 8px 6px;
    z-index: 35;
  }
  .skip-ad {
    position: absolute;
    right: 16px;
    bottom: calc(100% + 4px);
  }
  .mini {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 56px;
    padding: 0 6px 0 8px;
    border-radius: 14px;
    overflow: hidden;
    background: var(--ios-bar);
    backdrop-filter: saturate(180%) blur(20px);
    -webkit-backdrop-filter: saturate(180%) blur(20px);
    box-shadow: 0 4px 20px rgb(0 0 0 / 0.16), 0 0 0 0.5px rgb(0 0 0 / 0.08);
    cursor: pointer;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  .text :global(.title) {
    font-size: 15px;
    font-weight: 600;
    line-height: 20px;
  }
  .sub {
    font-size: 13px;
    line-height: 16px;
    color: var(--md-on-surface-variant);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .ctl {
    flex: none;
    width: 42px;
    height: 42px;
    display: grid;
    place-items: center;
    border: none;
    background: none;
    color: var(--md-on-surface);
    cursor: pointer;
  }
  .ctl:active {
    opacity: 0.4;
  }
  .progress {
    position: absolute;
    left: 0;
    bottom: 0;
    height: 2px;
    background: var(--md-primary);
  }
</style>
