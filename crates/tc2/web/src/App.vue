<script setup>
import { computed, defineAsyncComponent, onMounted, ref } from "vue";
import Dashboard from "./Dashboard.vue";
import Familia from "./Familia.vue";
import Marco from "./Marco.vue";
import Planificacion from "./Planificacion.vue";
import { TEXTOS, idiomaActual } from "./i18n.js";
import { aplicarTema, leerTema } from "./tema.js";

// Familia Accion (TASK-264): un chunk aparte que solo se pide con
// `panel.modo === "trabajo"`; en lectura el `v-if` no se cumple y el
// cargador no se llama. La garantia es del servidor (405 y 404 del chunk).
const AccionNav = defineAsyncComponent(() => import("./accion/index.js").then((m) => m.Nav));
const AccionContenido = defineAsyncComponent(() =>
  import("./accion/index.js").then((m) => m.Contenido),
);

const idioma = idiomaActual();
const t = TEXTOS[idioma];
document.documentElement.lang = idioma;

const pestana = ref("dashboard");
const tema = ref(leerTema());
const panel = ref(null);
const error = ref(false);
const proyecto = computed(() => (panel.value?.proyecto?.nombre ?? ""));
// Sin datos (error o carga) se trata como lectura: sin Accion.
const trabajo = computed(() => panel.value?.modo === "trabajo");

aplicarTema(tema.value);

function cambiarTema() {
  aplicarTema(tema.value);
}

function elegir(clave) {
  pestana.value = clave;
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
    <span
      id="modo"
      :class="['modo', { 'modo-trabajo': trabajo }]"
      :title="trabajo ? t.modoTrabajoAyuda : t.modoLecturaAyuda"
    >
      {{ trabajo ? t.modoTrabajo : t.modoLectura }}
    </span>
    <label class="tema">
      <span id="etiqueta-tema">{{ t.tema }}</span>
      <select id="selector-tema" v-model="tema" @change="cambiarTema">
        <option value="auto">{{ t.auto }}</option>
        <option value="claro">{{ t.claro }}</option>
        <option value="oscuro">{{ t.oscuro }}</option>
      </select>
    </label>
  </header>
  <nav class="familias">
    <Familia
      id="familia-informacion"
      familia="informacion"
      :nombre="t.informacion"
      :descripcion="t.informacionDescripcion"
      :pestanas="[{ id: 'pestana-dashboard', clave: 'dashboard', texto: t.dashboard }]"
      :activa="pestana"
      @elegir="elegir"
    />
    <Familia
      id="familia-trabajo"
      familia="trabajo"
      :nombre="t.trabajo"
      :descripcion="t.trabajoDescripcion"
      :pestanas="[{ id: 'pestana-planificacion', clave: 'planificacion', texto: t.planificacion }]"
      :activa="pestana"
      @elegir="elegir"
    />
    <AccionNav v-if="trabajo" :t="t" :activa="pestana" @elegir="elegir" />
  </nav>
  <main>
    <Marco
      v-show="pestana === 'dashboard'"
      familia="informacion"
      :nombre="t.informacion"
      :pestana="t.dashboard"
    >
      <Dashboard :panel="panel" :t="t" />
    </Marco>
    <Marco
      v-show="pestana === 'planificacion'"
      familia="trabajo"
      :nombre="t.trabajo"
      :pestana="t.planificacion"
    >
      <Planificacion :panel="panel" :t="t" />
    </Marco>
    <AccionContenido v-if="trabajo" v-show="pestana === 'bandeja'" :panel="panel" :t="t" />
  </main>
</template>
