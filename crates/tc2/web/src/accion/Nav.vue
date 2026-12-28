<script setup>
import Familia from "../Familia.vue";

defineProps({ t: { type: Object, required: true }, activa: { type: String, required: true } });
defineEmits(["elegir"]);
</script>

<template>
  <Familia
    id="familia-accion"
    familia="accion"
    :nombre="t.accion"
    :descripcion="t.accionDescripcion"
    :pestanas="[{ id: 'pestana-bandeja', clave: 'bandeja', texto: t.bandeja }]"
    :activa="activa"
    @elegir="$emit('elegir', $event)"
  />
</template>
