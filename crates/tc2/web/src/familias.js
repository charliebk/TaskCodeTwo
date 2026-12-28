// Las tres familias de pestanas del panel (ADR F11-2, pieza 1, TASK-264):
// color (variable de `estilos.css`) y trazo SVG del icono. El color nunca va
// solo: la cabecera lleva tambien icono, nombre y que se hace ahi.
export const FAMILIAS = {
  // Ojo: ver el proyecto.
  informacion: {
    color: "var(--informacion)",
    trazo: "M1 8s2.5-5 7-5 7 5 7 5-2.5 5-7 5-7-5-7-5zM8 10.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z",
  },
  // Pulso: el trabajo en curso.
  trabajo: { color: "var(--trabajo)", trazo: "M1 8h3l2-5 4 10 2-5h3" },
  // Rayo: decidir.
  accion: { color: "var(--accion)", trazo: "M9 1 3 9h4l-1 6 6-8H8l1-6z" },
};
