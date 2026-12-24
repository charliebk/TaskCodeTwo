// Textos de la app, es/en. El idioma sale de `navigator.language`; los textos
// de la API se pintan con interpolacion de Vue (escapada), nunca como HTML.
export const TEXTOS = {
  es: {
    titulo: "tc2 panel",
    tema: "Tema",
    auto: "Automático",
    claro: "Claro",
    oscuro: "Oscuro",
    dashboard: "Dashboard",
    planificacion: "Planificación",
    vacio: "Sin datos todavía.",
    sinConexion: "No se pudo leer el panel.",
    porEstado: "Tareas por estado",
    hitos: "Hitos",
    siguiente: "Siguiente",
    ninguna: "Ninguna",
    tareas: "Tareas",
    id: "Id",
    tituloTarea: "Título",
    estado: "Estado",
    hito: "Hito",
    terminadasDe: "terminadas de",
  },
  en: {
    titulo: "tc2 panel",
    tema: "Theme",
    auto: "Automatic",
    claro: "Light",
    oscuro: "Dark",
    dashboard: "Dashboard",
    planificacion: "Planning",
    vacio: "No data yet.",
    sinConexion: "The panel could not be read.",
    porEstado: "Tasks by state",
    hitos: "Milestones",
    siguiente: "Next",
    ninguna: "None",
    tareas: "Tasks",
    id: "Id",
    tituloTarea: "Title",
    estado: "State",
    hito: "Milestone",
    terminadasDe: "done of",
  },
};

export function idiomaActual() {
  return (navigator.language || "es").slice(0, 2) === "en" ? "en" : "es";
}
