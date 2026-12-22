<script setup>
defineProps({ panel: { type: Object, default: null }, t: { type: Object, required: true } });
</script>

<template>
  <section id="planificacion" role="tabpanel" class="panel">
    <p v-if="!panel || !panel.tareas.length" class="vacio">{{ t.vacio }}</p>
    <table v-else class="tareas">
      <caption>
        {{ t.tareas }}
      </caption>
      <thead>
        <tr>
          <th>{{ t.id }}</th>
          <th>{{ t.tituloTarea }}</th>
          <th>{{ t.estado }}</th>
          <th>{{ t.hito }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="x in panel.tareas" :key="x.id">
          <td>{{ x.id }}</td>
          <td>{{ x.titulo }}</td>
          <td>{{ x.estado }}</td>
          <td>{{ x.hito }}</td>
        </tr>
      </tbody>
    </table>
  </section>
</template>
