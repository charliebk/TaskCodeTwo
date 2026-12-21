// Pagina estatica del panel (TASK-240): pestanas, tema y textos es/en. Sin
// evaluacion dinamica de codigo; los textos de la API se pintan con `textContent`.
(function () {
  "use strict";

  var TEXTOS = {
    es: {
      tema: "Tema",
      auto: "Automático",
      claro: "Claro",
      oscuro: "Oscuro",
      dashboard: "Dashboard",
      planificacion: "Planificación",
      vacio: "Sin datos todavía.",
      sinConexion: "No se pudo leer el panel.",
    },
    en: {
      tema: "Theme",
      auto: "Automatic",
      claro: "Light",
      oscuro: "Dark",
      dashboard: "Dashboard",
      planificacion: "Planning",
      vacio: "No data yet.",
      sinConexion: "The panel could not be read.",
    },
  };

  var idioma = (navigator.language || "es").slice(0, 2) === "en" ? "en" : "es";
  var t = TEXTOS[idioma];
  var raiz = document.documentElement;
  raiz.lang = idioma;

  function texto(id, valor) {
    var e = document.getElementById(id);
    if (e) {
      e.textContent = valor;
    }
  }

  texto("etiqueta-tema", t.tema);
  texto("tema-auto", t.auto);
  texto("tema-claro", t.claro);
  texto("tema-oscuro", t.oscuro);
  texto("pestana-dashboard", t.dashboard);
  texto("pestana-planificacion", t.planificacion);
  texto("vacio-dashboard", t.vacio);
  texto("vacio-planificacion", t.vacio);

  // Tema: por defecto el del sistema (`prefers-color-scheme` en la CSS); el
  // selector fuerza claro u oscuro. El origen cambia con el puerto, asi que
  // lo guardado puede perderse: se tolera.
  var selector = document.getElementById("selector-tema");
  function aplicarTema(valor) {
    if (valor === "claro" || valor === "oscuro") {
      raiz.setAttribute("data-tema", valor);
    } else {
      raiz.removeAttribute("data-tema");
    }
  }
  var guardado = "auto";
  try {
    guardado = window.localStorage.getItem("tc2-tema") || "auto";
  } catch (e) {
    guardado = "auto";
  }
  selector.value = guardado;
  aplicarTema(guardado);
  selector.addEventListener("change", function () {
    aplicarTema(selector.value);
    try {
      window.localStorage.setItem("tc2-tema", selector.value);
    } catch (e) {
      /* sin almacenamiento: se queda en la sesion */
    }
  });

  // Pestanas.
  var botones = document.querySelectorAll(".pestanas button");
  function mostrar(nombre) {
    botones.forEach(function (b) {
      b.setAttribute("aria-selected", b.getAttribute("data-panel") === nombre ? "true" : "false");
    });
    ["dashboard", "planificacion"].forEach(function (p) {
      document.getElementById(p).hidden = p !== nombre;
    });
  }
  botones.forEach(function (b) {
    b.addEventListener("click", function () {
      mostrar(b.getAttribute("data-panel"));
    });
  });

  // Nombre del proyecto, de la misma API que `tc2 panel --json`.
  fetch("/api/v1/panel", { credentials: "same-origin" })
    .then(function (r) {
      return r.ok ? r.json() : Promise.reject(new Error(String(r.status)));
    })
    .then(function (d) {
      var p = d.panel && d.panel.proyecto ? d.panel.proyecto : d.proyecto;
      texto("proyecto", p && p.nombre ? p.nombre : "");
    })
    .catch(function () {
      texto("proyecto", t.sinConexion);
    });
})();
