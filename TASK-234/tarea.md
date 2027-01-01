---
formato: 2
id: "TASK-234"
titulo: "fricciones parte d: devolver al plan, rama heredada y avisos falsos de review (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-234-fricciones-parte-d-devolver-al-plan-rama"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:identidad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/estimacion/real.rs", "desviacion:crates/tc2/src/metricas/fila.rs"]}
estimacion:
  calculada: "2026-12-20T23:33:12Z"
  nivel: "carril+complejidad+tamano"
  n: 5
  por_fase: {implementacion: [106, 107], rondas: [0, 0], cierre: [73, 81]}
  total: [141, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: 22019317
tokens_revision: 7319799
creado: "2026-12-20"
actualizado: "2026-12-21"
dependencias: []
---
## Objetivo

Troceo de TASK-225 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-225, seccion Troceo; lista de fricciones en el cuerpo de TASK-225. Parte d: fricciones 1, 2, 3 (tc2 identidad sin personas.yml, decision de Carlos: entra aqui) y 7; cierra la tabla de la lista entera.

## Criterios de aceptacion

- [ ] Hay una orden idempotente para devolver una tarea al plan que rechaza con cambios sin commit (test)
- [ ] tc2 identidad funciona sin personas.yml (test)
- [ ] Cada friccion de la lista de TASK-225 queda corregida o con su motivo de no hacerlo en el Resultado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado (parte d de la antigua TASK-225, fricciones 1, 2, 3, 7 y 10):
- Identidad sin lista: `tc2 identidad` sin `personas.yml` verifica la cuenta por la API (`cuenta_de_persona`, extraida de `asignable`), guarda la cache y avisa con la entrada exacta para la lista. `resolver` y `quien_ejecuta` siguen exigiendo la lista (RR-04, comprobado por la revision con tres mutantes).
- Orden nueva `tc2 replanificar TASK-NNN`:
  - pasa de `en-curso` a `en-diseno` con `plan_aprobado: false`;
  - responde `sin-cambios` si la tarea ya esta en diseno sin aprobar, y `estado-no-valido` si esta en diseno con el plan aprobado;
  - rechaza con `cambios-sin-guardar`, `sin-publicar` o `sin-rama`;
  - devuelve `arreglo=tc2 plan TASK-NNN`.
- Rama heredada: `start` sustituye la rama de la madre por la derivada solo si la tarea no se ha arrancado nunca (sin fila `start`); si no, sigue `rama-invalida`.
- Avisos de `review`: un fichero oculto citado (`.gitignore`) y las rutas de los criterios cuentan como citadas.
- `tests/hallazgos.rs` sin el `GIT_DIR` inerte.

Verificacion rapida en verde: 2758 s (a6341674) y 2712 s (799369fd).

Revision (rust-wasm-reviewer, opus):
- R1 (a6341674): 0-1-2.
  - IMPORTANTE: `replanificar` deshacia un plan aprobado.
  - MENOR: `start` sobre una tarea liberada sustituia su rama.
  - MENOR: faltaba un test de los criterios en `review`.
  - Corregidos los tres.
- R2 (799369fd): verde, sin hallazgos nuevos.

Desviaciones aceptadas:
- `replanificar` sobre una terminada responde `motivo=terminada`.
- Los motivos son directos, sin `worktree-motivo`.
- `replanificar` no entra en `FASES` de config.
- Una cita de extension (`.rs`) cuenta como ruta.

Tabla de cierre de las 16 fricciones de la TASK-225 (2026-12-20):

| # | Friccion | Donde queda |
|---|---|---|
| 1 | Partes troceadas heredan la rama de la madre | Corregida en TASK-234 |
| 2 | No hay orden para devolver al plan | Corregida en TASK-234 (`tc2 replanificar`) |
| 3 | `tc2 identidad` sin `personas.yml` | Corregida en TASK-234 |
| 4 | `doctor` da `status-line pegar-a-mano` aunque ya este | Sin corregir: es diseno documentado (C2 de TASK-028). Se da de alta una tarea nueva para que `doctor` lea `.claude/settings*.json` |
| 5 | `desinstalar` escribe en stderr | Corregida en TASK-231 |
| 6 | `new --tipo` sin `chore` | TASK-233 (tipo y carril); la CI de `chore/` va en TASK-238 |
| 7 | `desviacion:.gitignore` y `no-instalado:...code-quality-reviewer` | Desviacion corregida en TASK-234. El `no-instalado` sigue saliendo con el binario instalado (develop 071dcbdc); queda por comprobar al actualizar el binario |
| 8 | `finish` sin nada visible al acabar bien | Corregida en TASK-231 |
| 9 | `auto` sobre terminada da `rechazada` | Corregida en TASK-231 |
| 10 | `GIT_DIR` inerte en `tests/hallazgos.rs` | Corregida en TASK-234 |
| 11 | `plan` nombra agentes del plugin legado | TASK-224 (terminada); el binario instalado (071dcbdc) aun los pide |
| 12 | `auto` da `revisoras=[]` | TASK-224 (terminada); el binario instalado (071dcbdc) aun da `[]` |
| 13 | `autorrevision` rechaza 4D con detalle | Corregida en TASK-232 |
| 14 | `auto` abre el PR sin autorrevision | Corregida en TASK-231 |
| 15 | Rondas locales que no cuentan | Corregida en TASK-232 |
| 16 | `finish` no registra tokens por fase | Corregida en TASK-233 |

Pendientes de tarea propia (lista de hallazgos-210, no de las 16):
- 17: no hay `trocear`.
- 18: `worktree-motivo=error` sin causa en `finish`.
- 19: la estimacion ignora el troceo.
- 20: los cierres locales salen `cierre-desconocido` y `review` guarda `ronda=1`; la segunda parte la corrige TASK-232 cuando se use el binario nuevo.
- 21: `review --informe` sin modo sin red ante un 503.
- 22: subida de carril sin salida, que `tc2 replanificar` ya resuelve.

## Autorrevision

- 4D — a6341674: helper buscado (cuenta_de_persona extraida de asignable, molde de Liberar para Replanificar, worktree_publicado, rama_de y partes_de_rama, rutas_del_plan para los criterios), usos buscados (resolver, quien_ejecuta, avisos de alcance, tests C8 y rama_mal_formada), criterios citados (1, 2, 3 y fricciones 1, 7, 10), 6 tests mutados
- 4D ronda 2 — 799369fd: helper buscado (transiciones del cuerpo reutilizadas para la fila start, por_estado de Replanificar), usos buscados (Replanificar, heredada en toma, seccion de criterios en avisos_4d), criterios citados (1, friccion 1 y 7), 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 106 | 63 | 43 | 0.69 | 1.69 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 73 | 67 | 6 | 0.09 | 1.09 |
| total | 141 | 130 | 11 | 0.09 | 1.09 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:22Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:17:47Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T23:33:12Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T01:26:01Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T02:40:57Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-21T02:40:57Z | implementacion | agente:a4852205cc82bab9a | 208 | 922556 | 21025147 | 71406 | - | 22019317 | - | - |
| 2026-12-21T02:40:57Z | revision | agente:afe2788bcadaaa065 | 98 | 374941 | 6907754 | 37006 | - | 7319799 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a4852205cc82bab9a | claude-sonnet-5-5 |
| agente:afe2788bcadaaa065 | claude-opus-5-5 |
