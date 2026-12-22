<script setup>
defineProps({ panel: { type: Object, default: null }, t: { type: Object, required: true } });
</script>

<template>
  <section id="dashboard" role="tabpanel" class="panel">
    <p v-if="!panel" class="vacio">{{ t.vacio }}</p>
    <template v-else>
      <h2>{{ t.porEstado }}</h2>
      <ul class="estados">
        <li v-for="e in panel.por_estado" :key="e.estado">
          <strong>{{ e.n }}</strong> {{ e.estado }}
        </li>
      </ul>
      <h2>{{ t.hitos }}</h2>
      <ul>
        <li v-for="h in panel.hitos" :key="h.hito">
          {{ h.codigo }}{{ h.titulo ? " - " + h.titulo : "" }}: {{ h.terminadas }}
          {{ t.terminadasDe }} {{ h.total }}
        </li>
      </ul>
      <p>
        <strong>{{ t.siguiente }}:</strong> {{ panel.siguiente ?? t.ninguna }}
      </p>
    </template>
  </section>
</template>
