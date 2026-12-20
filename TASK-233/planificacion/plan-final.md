# Plan — TASK-233: fricciones parte c: tokens por fase y tipo chore (troceo de TASK-225)

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se señalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 70 min (de la rama abierta al cierre con merge; señales: ~8 ficheros de código en tres capas — `finish`/`Terminar`, `## Coste` y el resumen F8-7 —, el tipo nuevo con su carril, tres regex de dos workflows y su documento, la referencia regenerada)

Fricciones 16 y 6 de la lista de TASK-225. Dos cambios independientes (arquitectura):

1. **`finish --tokens` (criterio 1).** `finish [--json] TASK-NNN [--tokens diseno=N,implementacion=N,revision=N]`. Hoy `finish` solo lee el id (`crates/tc2/src/terminar/mod.rs:88-98`; la suposición de TASK-225 de que ya aceptaba tokens era falsa — arquitectura). El parseo va primero: forma mala → `uso motivo=tokens-invalidos`, sin leer ni escribir nada (riesgos, modo 3). Los tokens entran en `Terminar` con `con_tokens` (como `con_modo`/`con_commits`, `crates/tc2/src/ciclo/operacion.rs:296-318`) y se aplican dentro de `escribir_con` (`operacion.rs:388-395`), en el mismo commit del cierre: una fila de `## Coste` por fase con fuente `finish` (desglose `-`, `total` = N) y la suma a `tokens_<fase>` con `tokens_de` (`crates/tc2/src/tarea/coste.rs:243-252`). El formato de la fila se extrae de `Coste::aplicar_a` (`coste.rs:324-328`) a `fila_de_coste`, que usan los dos. La línea gana `tokens=registrados` o `tokens=omitido:<motivo>` (`ya-terminada`, `fuera-de-rango`).
2. **Resumen F8-7 por fase (criterio 1).** `Resumen` (`crates/tc2/src/metricas/resumen.rs:18-38`) gana `tokens_por_fase` desde `Fila::tokens` (`crates/tc2/src/metricas/fila.rs:72`): en texto, una línea con las fases registradas tras la tabla de coste; en JSON, `resumen.tokens_por_fase` con `tokens_json` (`crates/tc2/src/metricas/mod.rs:819`). `tokens` (total) no cambia.
3. **`tipo: chore` (criterio 2).** `chore` entra en `TIPOS` (`crates/tc2/src/tarea/modelo.rs:13`); `Carril::declarado` (`crates/tc2/src/carril.rs:74-80`) da `Fix` para `fix` y `chore`. Rama `chore/task-NNN-<slug>` contra `develop` (sin cambios en `git::nombre_de_rama`, `crates/tc2/src/git/mod.rs:322`, ni en `rama_valida`, `crates/tc2/src/git/rama.rs:197`). En el mismo commit, `chore` en los regex de `.github/workflows/carril.yml:151`, `.github/workflows/revision-ia.yml:328` y `:365`, y en `docs/ci/carril.md:19` (riesgos, modo 1).
4. `USO_FINISH` (`crates/tc2/src/i18n/catalogo/terminar.rs:4-6`) gana `--tokens`; se regeneran `docs/referencia.md` y `docs/referencia.en.md`. La viñeta de cierre de la skill (`plugin/skills/auto/SKILL.md`, la de `motivo=merge-pr`) dice que los tokens son los de los subagentes por fase (riesgos, modo 2).

Orden: 3 (corto y aislado), después 1, 2 y 4.

## Reutilizacion (Regla 4D)

- `TIPOS` — `crates/tc2/src/tarea/modelo.rs:13` (usos: `alta.rs:187-188`, `modelo.rs:870`, `modelo.rs:1187`, test `alta.rs:916`): un valor más en la lista única.
- `Carril::declarado` — `crates/tc2/src/carril.rs:74` (usos: `auto/mod.rs:212` y la selección): una rama más del `if`.
- `tokens_de` y `ENTERO_SEGURO` — `crates/tc2/src/tarea/coste.rs:243`, `:45`: el campo de cada fase y el tope de la 0.16.
- Formato de la fila de `## Coste` — `CABECERA_COSTE` `coste.rs:31` y la fila de `aplicar_a` `coste.rs:324-328`: se extrae a `fila_de_coste` para no copiarla.
- `Terminar` con sus `con_*` — `crates/tc2/src/ciclo/operacion.rs:254-331`: el mismo patrón para `con_tokens`; el resumen ya se calcula de lo escrito (`terminar/mod.rs:112-120`).
- `tokens_json` — `crates/tc2/src/metricas/mod.rs:819` (usos: `mod.rs:815`, `:837`): el JSON por fase del resumen.
- Nuevo: `con_tokens`, el parseo de `--tokens` y el campo `tokens_por_fase`. Ni módulo ni campo de frontmatter: `tokens_diseno/implementacion/revision` ya existen (`crates/tc2/src/alta.rs:843-845`).

## Desacuerdos entre roles, y como se resuelven

- **`--tokens` malformado: rechazar o seguir.** Arquitectura no lo trata; riesgos (modo 3) distingue forma (rechazo `uso` antes de escribir) y valor (omitir con aviso y cerrar). TASK-225 decía «registro de mejor esfuerzo, nunca bloqueante». Gana riesgos: un `uso` antes de leer nada no deja nada a medias y se repite sin la opción; un valor fuera de rango no tumba un cierre ya mergeado.
- **Por dónde entran los tokens.** Arquitectura señala como su mayor preocupación que la cifra la sabe el agente y `finish` lo lanza la persona; riesgos ve el doble conteo con `pausa --sesion`. No discrepan en la solución (`finish --tokens`, como dice el criterio), sí en el peligro principal. Se cubren los dos: `tokens=omitido:ya-terminada` en la línea y la semántica «solo subagentes» en el uso y la skill.
- **Mayor riesgo.** Arquitectura no ve riesgo en `chore` (solo «sumar a los regex»); riesgos lo pone primero porque la CI pasa en silencio con menos datos. Gana riesgos: los regex van en el mismo commit y con test.
- Coincidencia alta en lo demás; ambos partieron del diseño verificado de TASK-225: no es consenso independiente.

## Riesgos aceptados y que los contiene

- Doble conteo con `pausa --sesion` (riesgos, modo 2) — semántica escrita en el uso y la skill; el resumen por fase lo hace visible. No se puede detectar automáticamente.
- Tokens que no entran tras un primer `finish` sin ellos (riesgos, modo 4) — `tokens=omitido:ya-terminada`; se acepta no escribir en tareas terminadas.
- Binario viejo en el equipo que no lee `tipo: chore` (riesgos, compatibilidad) — el aviso de versión de `doctor`; inevitable si se añade el tipo.
- El total del resumen mezcla bytes de `operaciones_git` (riesgos, modo 5) — preexistente; el desglose por fase lo enseña; fuera de alcance.
- Vuelta atrás de `chore` deja tareas ilegibles (riesgos) — migrarlas a `fix` antes de quitarlo.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1 (finish registra y el resumen muestra):
  1. Integración en `crates/tc2/tests/terminar.rs`: `finish --tokens diseno=1000,revision=300` en verde → `tokens_diseno: 1000`, `tokens_revision: 300`, dos filas `finish` en `## Coste`, línea con `tokens=registrados`, y el resumen (texto y `--json`) con `diseno=1000` y `revision=300` por fase. Mutación: no llamar a la escritura de tokens → rojo.
  2. Integración en `terminar.rs`: `--tokens diseno=1.2M` → código 2, `uso motivo=tokens-invalidos`, sin merge ni escritura; el `finish` repetido sobre una terminada con `--tokens` → `sin-cambios ... tokens=omitido:ya-terminada` y los tokens no cambian.
  3. Unitario en `crates/tc2/src/tarea/coste.rs`: `fila_de_coste` da la misma fila que antes daba `aplicar_a` (el test existente `primera_fila_y_tokens_de_la_fase` sigue verde) y la fila `finish` la lee `costes()` con su total.
- Criterio 2 (`new --tipo chore` con su carril):
  1. Integración en `crates/tc2/tests/alta.rs`: `new "x" --tipo chore` → `rama=chore/task-NNN-x`, `tipo: chore` en el `tarea.md`, y `carril` declarado `fix` (`Carril::declarado`). Mutación: quitar `chore` de `TIPOS` → `uso`.
  2. Test de lint en `crates/tc2/tests/carril.rs`: el regex de rama de tarea de `carril.yml` y `revision-ia.yml` casa `chore/task-240-x` y `feature|fix|hotfix`, y cubre todos los `TIPOS` salvo `release`. Mutación: quitar `chore` de un regex → rojo.

## Lo que necesita decision de una persona

- Aprobar que `chore` vaya al carril `fix` (el mínimo por ficheros lo sube si hace falta).
- Aprobar que `--tokens` mal escrito rechace el `finish` antes de hacer nada.
- El plan entero, con `tc2 approve`.

## Troceo

Pasa de 60 min (70) y no se trocea: los dos criterios son cortos (`chore` ~20 min con los workflows, tokens ~50) y separarlos duplica el ciclo de plan, revisión y cierre por menos de lo que cuesta; Carlos pidió no volver a trocear.

## Decisiones de la persona

- Resuelta en automático con la opción más segura: `chore` → carril `fix` (no `errata`, que lanza 0 roles de diseño).
- Resuelta en automático: `--tokens` con forma mala da `uso` sin escribir nada; con valor fuera de rango, `tokens=omitido:fuera-de-rango` y el cierre sigue (gana riesgos).
- Resuelta en automático: los tokens solo entran en el `finish` que cierra; uno repetido sobre una tarea terminada no escribe y lo dice.
- Resuelta en automático: `--tokens` son los de los subagentes por fase (semántica de la 0.16); se escribe en el uso y en la skill para evitar el doble conteo con `pausa --sesion`.
