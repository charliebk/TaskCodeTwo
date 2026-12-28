<script setup>
// Marco del contenido con el color de su familia y la franja
// «icono Familia › Pestaña», para que la familia se vea tambien al
// desplazarse (TASK-264). `aviso`, si lo hay, va fijo bajo la franja.
import Icono from "./Icono.vue";
import { FAMILIAS } from "./familias.js";

defineProps({
  familia: { type: String, required: true },
  nombre: { type: String, required: true },
  pestana: { type: String, required: true },
  aviso: { type: String, default: "" },
});
</script>

<template>
  <div class="marco" :style="{ '--color': FAMILIAS[familia].color }">
    <p class="franja">
      <Icono :familia="familia" />
      <strong>{{ nombre }}</strong> › {{ pestana }}
    </p>
    <p v-if="aviso" class="aviso" role="note">{{ aviso }}</p>
    <slot />
  </div>
</template>
