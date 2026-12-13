<!-- Vue 3 wrapper — lifecycle-safe: create on mount, dispose on unmount. -->
<script setup>
import { onBeforeUnmount, onMounted, ref } from "vue";
import { createPlayer } from "@rustmotion/web/player";

const props = defineProps({
  wasmUrl: { type: String, required: true },
  projectUrl: { type: String, required: true },
  captions: { type: Boolean, default: true },
});
const emit = defineEmits(["ready"]);
const host = ref(null);
let player = null;

onMounted(() => {
  player = createPlayer(host.value, {
    wasmUrl: props.wasmUrl,
    projectUrl: props.projectUrl,
    captions: props.captions,
    deepLink: true,
  });
  player.ready.then(() => emit("ready", player)).catch(() => {});
});

onBeforeUnmount(() => {
  if (player) player.dispose();
  player = null;
});
</script>

<template>
  <div ref="host" class="rustmotion-host" />
</template>

<style scoped>
.rustmotion-host {
  width: 100%;
  aspect-ratio: 16 / 9;
}
</style>
