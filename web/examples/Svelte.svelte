<!-- Svelte wrapper — lifecycle-safe: create on mount, dispose on destroy. -->
<script>
  import { onDestroy, onMount } from "svelte";
  import { createPlayer } from "@rustmotion/web/player";

  export let wasmUrl;
  export let projectUrl;
  export let captions = true;

  let host;
  let player = null;

  onMount(() => {
    player = createPlayer(host, { wasmUrl, projectUrl, captions, deepLink: true });
    player.ready.catch(() => {
      /* the player renders its own error overlay */
    });
  });

  onDestroy(() => {
    if (player) player.dispose();
    player = null;
  });
</script>

<div bind:this={host} class="rustmotion-host"></div>

<style>
  .rustmotion-host {
    width: 100%;
    aspect-ratio: 16 / 9;
  }
</style>
