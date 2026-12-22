// Tema: por defecto el del sistema (`prefers-color-scheme` en la CSS); el
// selector fuerza claro u oscuro. El origen cambia con el puerto, asi que lo
// guardado puede perderse: se tolera.
const CLAVE = "tc2-tema";

export function leerTema() {
  try {
    return window.localStorage.getItem(CLAVE) || "auto";
  } catch {
    return "auto";
  }
}

export function aplicarTema(valor) {
  const raiz = document.documentElement;
  if (valor === "claro" || valor === "oscuro") {
    raiz.setAttribute("data-tema", valor);
  } else {
    raiz.removeAttribute("data-tema");
  }
  try {
    window.localStorage.setItem(CLAVE, valor);
  } catch {
    /* sin almacenamiento: se queda en la sesion */
  }
}
