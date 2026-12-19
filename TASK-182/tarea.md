---
formato: 2
id: "TASK-182"
titulo: "helper de test para convertir listas de str en Vec de String"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-182-helper-de-test-para-convertir-listas-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 1093846
tokens_revision: 3232514
creado: "2026-12-02"
actualizado: "2026-12-10"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

MEN-3 de TASK-057a: los tests repiten la conversion de &[&str] a Vec<String>.

## Criterios de aceptacion
- [x] un helper de test en un modulo comun sustituye todas las conversiones repetidas
- [x] ningun test cambia de resultado

## Resultado

- Hay un modulo comun de test nuevo, `crate::prueba` (`#[cfg(test)]`), con `cadenas(&[&str]) -> Vec<String>`. Sustituye en los tests de la libreria tc2 a:
  - 13 funciones helper (`use crate::prueba::cadenas as <nombre>`);
  - 9 closures;
  - 22 conversiones en linea.
- Las llamadas de los tests no cambian. La libreria da los mismos 700 tests pasados, con los mismos nombres que en develop. El mutante del helper pone 44 en rojo.
- Fuera de alcance:
  - `tests/*.rs` y `xtask`: son otros crates y no ven un helper `#[cfg(test)]` de la libreria.
  - Los helpers que devuelven `BTreeSet` (`duplicacion::borrados` y `solape::conjunto`): son otro tipo.
  - Las conversiones de codigo de produccion: no son de test.

Revision en dos rondas, aprobada:
- Ronda 1: la revisora aprobo con cuatro MENORES.
  - MEN-1 y MEN-2 (conversiones en linea que quedaban): corregidas. Como la correccion toca 15 ficheros, se paso por una verificacion acotada en lugar de verificar-menores.
  - MEN-3 y MEN-4: aceptados, por los motivos de arriba.
- Ronda 2: verifico la correccion; todas las lineas son de test y la lista de tests es identica.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T08:30:30Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T08:31:17Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T08:31:19Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T09:17:36Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T09:54:31Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T10:24:40Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 4dedf9a7
- 4D — 4dedf9a7: helper buscado (git::prueba no encaja: es soporte de git; se crea crate::prueba), usos buscados (13 fn y 9 closures en la libreria; ninguna copia queda tras el cambio), criterios citados (TASK-182), 1 test mutado (el helper: 44 tests en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T09:17:36Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 14 | 9505 | 1080346 | 3981 | 0 | 1093846 | - | - |
| 2026-12-10T09:31:59Z | revision | agente:a2bcb762f3343f4f2 | 40 | 106286 | 1787759 | 13554 | 1 | 1907639 | 1 | rust-wasm-reviewer |
| 2026-12-10T10:01:23Z | revision | agente:a618069dbafeb83f0 | 30 | 96385 | 1216596 | 11864 | 1 | 1324875 | 2 | rust-wasm-reviewer |
- 4D ronda 1 — cdf2d6da: helper buscado (crate::prueba::cadenas), usos buscados (las conversiones en linea de test que cita el revisor; las de produccion siguen igual), criterios citados (MEN-1 y MEN-2), 0 tests nuevos (el mutante del helper ya cubre los usos)

## Duracion

- Estimada: 35 min
- Real (de la rama abierta al cierre con merge, sin pausas): 113 min
- Paso de la hora: 113 min reales frente a 35 estimados
- Cierre (finish): 1396 s, de 2026-12-10T10:01:24Z a 2026-12-10T10:24:40Z
