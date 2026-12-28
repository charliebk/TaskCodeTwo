<script setup>
// Cabecera de una familia (icono, nombre, que se hace ahi) y su `tablist`.
// Los `id` llegan literales de quien la usa, para que el marcado de cada
// familia viaje en su propio fichero (Accion, en su chunk; TASK-264).
import Icono from "./Icono.vue";
import { FAMILIAS } from "./familias.js";

defineProps({
  id: { type: String, required: true },
  familia: { type: String, required: true },
  nombre: { type: String, required: true },
  descripcion: { type: String, required: true },
  // [{ id, clave, texto }]
  pestanas: { type: Array, required: true },
  activa: { type: String, required: true },
});
defineEmits(["elegir"]);
</script>

<template>
  <section :id="id" class="familia" :style="{ '--color': FAMILIAS[familia].color }">
    <h2 :id="id + '-cabecera'" class="familia-cabecera">
      <Icono :familia="familia" />
      {{ nombre }}
    </h2>
    <p class="familia-descripcion">{{ descripcion }}</p>
    <div role="tablist" :aria-labelledby="id + '-cabecera'">
      <button
        v-for="p in pestanas"
        :id="p.id"
        :key="p.clave"
        role="tab"
        :aria-selected="activa === p.clave"
        @click="$emit('elegir', p.clave)"
      >
        {{ p.texto }}
      </button>
    </div>
  </section>
</template>
