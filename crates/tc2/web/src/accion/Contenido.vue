<script setup>
// Bandeja de solo lectura con `pendiente_de_ti[]` del contrato v1; los
// botones de decision llegan con la TASK-268.
import Marco from "../Marco.vue";

defineProps({ panel: { type: Object, default: null }, t: { type: Object, required: true } });
</script>

<template>
  <Marco familia="accion" :nombre="t.accion" :pestana="t.bandeja" :aviso="t.accionAviso">
    <section id="bandeja" role="tabpanel" aria-labelledby="pestana-bandeja" class="panel">
      <p v-if="!panel || !panel.pendiente_de_ti.length" class="vacio">{{ t.bandejaVacia }}</p>
      <table v-else class="tareas">
        <caption>
          {{ t.pendienteDeTi }}
        </caption>
        <thead>
          <tr>
            <th>{{ t.id }}</th>
            <th>{{ t.tituloTarea }}</th>
            <th>{{ t.puerta }}</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="x in panel.pendiente_de_ti" :key="x.id">
            <td>{{ x.id }}</td>
            <td>{{ x.titulo }}</td>
            <td>{{ x.puerta }}</td>
          </tr>
        </tbody>
      </table>
      <p class="vacio">{{ t.botonesLuego }}</p>
    </section>
  </Marco>
</template>
