// Familia Accion (ADR F11-2, TASK-264): unico punto de entrada de su chunk.
// `App.vue` solo lo importa en diferido y con `panel.modo === "trabajo"`; el
// servidor no sirve el chunk sin `tc2 panel --trabajo` (404). Todo control
// que cambie el proyecto vive aqui y en ningun otro sitio de `web/src`.
export { default as Nav } from "./Nav.vue";
export { default as Contenido } from "./Contenido.vue";
