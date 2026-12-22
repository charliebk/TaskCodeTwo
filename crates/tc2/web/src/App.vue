<script setup>
import { computed, onMounted, ref } from "vue";
import Dashboard from "./Dashboard.vue";
import Planificacion from "./Planificacion.vue";
import { TEXTOS, idiomaActual } from "./i18n.js";
import { aplicarTema, leerTema } from "./tema.js";

const idioma = idiomaActual();
const t = TEXTOS[idioma];
document.documentElement.lang = idioma;

const pestana = ref("dashboard");
const tema = ref(leerTema());
const panel = ref(null);
const error = ref(false);
const proyecto = computed(() => (panel.value?.proyecto?.nombre ?? ""));

aplicarTema(tema.value);

function cambiarTema() {
  aplicarTema(tema.value);
}

// Misma API que `tc2 panel --json`.
onMounted(async () => {
  try {
    const r = await fetch("/api/v1/panel", { credentials: "same-origin" });
    if (!r.ok) throw new Error(String(r.status));
    panel.value = await r.json();
  } catch {
    error.value = true;
  }
});
</script>

<template>
  <header class="cabecera">
    <h1 id="titulo">{{ t.titulo }}</h1>
    <span id="proyecto" class="proyecto">{{ error ? t.sinConexion : proyecto }}</span>
    <label class="tema">
      <span id="etiqueta-tema">{{ t.tema }}</span>
      <select id="selector-tema" v-model="tema" @change="cambiarTema">
        <option value="auto">{{ t.auto }}</option>
        <option value="claro">{{ t.claro }}</option>
        <option value="oscuro">{{ t.oscuro }}</option>
      </select>
    </label>
  </header>
  <nav class="pestanas" role="tablist">
    <button
      id="pestana-dashboard"
      role="tab"
      :aria-selected="pestana === 'dashboard'"
      @click="pestana = 'dashboard'"
    >
      {{ t.dashboard }}
    </button>
    <button
      id="pestana-planificacion"
      role="tab"
      :aria-selected="pestana === 'planificacion'"
      @click="pestana = 'planificacion'"
    >
      {{ t.planificacion }}
    </button>
  </nav>
  <main>
    <Dashboard v-show="pestana === 'dashboard'" :panel="panel" :t="t" />
    <Planificacion v-show="pestana === 'planificacion'" :panel="panel" :t="t" />
  </main>
</template>
