<script setup>
import { FAMILIAS } from "./familias.js";

defineProps({ familia: { type: String, required: true } });
</script>

<template>
  <svg
    class="icono"
    viewBox="0 0 16 16"
    aria-hidden="true"
    fill="none"
    stroke="currentColor"
    stroke-width="1.5"
    stroke-linecap="round"
    stroke-linejoin="round"
  >
    <path :d="FAMILIAS[familia].trazo" />
  </svg>
</template>
