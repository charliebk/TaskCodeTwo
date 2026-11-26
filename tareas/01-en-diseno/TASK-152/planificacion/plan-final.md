# Plan — TASK-152: Regla 4D: Saneado de texto y escape de ordenes

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 45 min

Señales: 5 ficheros de código (`tablero.rs`, `plataforma/errores.rs`, `instalacion.rs`, `init/inventario.rs`, `desinstalar/mod.rs`), una capa (utilidades de texto y de orden) y 2 criterios. **No se trocea.** Un commit por ID del informe (`docs/auditoria-4d-2026-11-25.md`, ola 2).

1. **4D-04: una sola lista de caracteres de formato.**
   - `tablero::sanear` (`tablero.rs:282`) deja su cierre `formato` y filtra con `crate::dato::es_de_formato` (`dato.rs:120`). Así quita también las etiquetas invisibles (E0001, E0020-E007F) y 600-605, 6DD, 70F, 206A-206F y FFF9-FFFB. Se actualiza su doc, que hoy enumera la lista.
   - `plataforma::errores::sanear` (`plataforma/errores.rs:37`), el tercer saneado, quita además los caracteres de formato con la misma función. Lo usan los diagnósticos de `lectura`, `plan`, `identidad` y `plataforma`, que pasan a no dejar entrar texto bidi.
   - No se fusionan las dos funciones: hacen cosas distintas (una junta espacios y corta con `…`; la otra corta a 200 sin `…` y recorta), y cambiar sus salidas cambiaría líneas del contrato. Comparten la regla, que es lo duplicado.
2. **4D-05: un solo escape para el shell de la persona.**
   - Se crea `Sistema::comillas(self, s: &str) -> String` en `instalacion.rs`, junto a `Sistema`: comillas simples, `''` en Windows (PowerShell) y `'\''` en Mac y Linux (`sh`).
   - `init::inventario::comillas(s, windows)` se borra, y su llamada (`init/inventario.rs:206`) usa `Sistema::actual().comillas(..)`.
   - `desinstalar::orden_borrar` (`desinstalar/mod.rs:371`) usa `sistema.comillas(&r)` en las dos ramas.
   - Los tests de `comillas_para_sh` y `comillas_para_powershell` pasan a `instalacion.rs` sobre la función única. El de `orden_borrar` se queda, porque prueba la orden completa.

## Reutilizacion (Regla 4D)

- Se reutiliza `dato::es_de_formato`, la lista completa (categoría Cf), que ya usan `dato::plano` y `hallazgos`. No se crea ninguna lista nueva.
- Se reutiliza `instalacion::Sistema` y `Sistema::actual()`, que ya decide el sistema en desinstalar. La función de comillas nueva sustituye a dos copias (`init::inventario::comillas` y el `replace` en línea de `orden_borrar`), así que el balance es de una función menos.
- Buscado con `git grep`: `replace('\'', "''")`, `'\\''`, `is_control()`, `200B` y `sanear(`. No hay más copias del escape. `dato::plano` ya usa `es_de_formato`.

## Riesgos aceptados y que los contiene

- **Salidas que cambian.** `board`, `status`, solape, progreso y los diagnósticos quitan más caracteres invisibles que antes. Es el objetivo, y solo afecta a texto ajeno con caracteres invisibles. Lo contiene un test por función con un carácter que antes pasaba.
- **Init en Windows.** Init pasa de `cfg!(windows)` a `Sistema::actual()`, que también se decide en compilación: mismo resultado. Lo contiene el test de la orden en `init`.

## Plan de pruebas

Tests nuevos por criterio:

- **4D-04 (2 tests):**
  - `tablero::sanear` quita U+E0041 (etiqueta), U+FFF9 y U+2066 y conserva el texto. Mutante: volver a la lista propia → rojo por la etiqueta.
  - `errores::sanear` quita U+202E. Mutante: quitar el filtro → rojo.
- **4D-05 (1 test movido y ampliado):** `Sistema::comillas` con sh y PowerShell (los casos actuales de los dos tests de init) más la ruta con `'` de `orden_borrar`. Mutante: cambiar `''` por `'\''` en Windows → rojo. El test existente de `orden_borrar` sigue.
- **Tests pesados:** ninguno.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»):

1. Los diagnósticos de `plataforma::errores::sanear` también quitan los caracteres de formato: sí (opción recomendada).
2. `tablero::sanear` y `errores::sanear` se quedan como dos funciones con una regla común, sin fusionarlas: sí.
