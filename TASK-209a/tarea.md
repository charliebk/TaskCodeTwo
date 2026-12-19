---
formato: 2
id: "TASK-209a"
titulo: "modo de revision y review local (parte a de TASK-209)"
tipo: "feature"
sprint: 0
etiquetas: ["cli", "github"]
complejidad: "alta"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-209-revision-local-y-cierre-sin-puertas"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2200900
tokens_implementacion: 24467622
tokens_revision: 11951317
creado: "2026-12-16"
actualizado: "2026-12-17"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

Crea `revision::modo` con la marca explicita (o las dos senales, segun decida Carlos), extrae el parseo del check a `hallazgos`, y `review --informe` guarda el informe local con origen por `GuardarRevision`.

Objetivo de la tarea entera:

> Parada tras la TASK-069a (decision de Carlos, 2026-12-16): con el codigo de hoy `tc2` no puede cerrar ninguna tarea en un repo privado de cuenta gratuita, el caso de Topoplanet (D2a de F1-5: sin rulesets ni entorno `revisor`, sin revision IA en CI). `finish` rechaza con `regla-4d-sin-informe` sin un `revision-ia-<sha12>.json` en la rama de estado (`ciclo/operacion.rs:328-343`), que solo guarda `review` al leer el check del PR (`revision/mod.rs:395-404`); sin `plataforma.revisor_id`, `review` da `sin-revisor`, `auto` se para (`auto/mod.rs:402`) y `finish` sale `puertas-sin-origen` antes de mirar si la persona ya mergeo (`terminar/mod.rs:274-288`, `plataforma/puertas.rs:301-323`). Hace falta el modo sin puertas que promete F1-10 (paradas locales): `review` guarda un informe local validado (`tc2 hallazgos validar/veredicto`) por el mismo `GuardarRevision`, y `finish` cierra cuando la persona ya mergeo el PR. Absorbe TASK-206 (finish sin salida tras mergear el PR a mano en el E2E) y el criterio de TASK-198 «finish sin workflow de revision IA no debe mandar relanzar review». Desbloquea el piloto de Topoplanet (TASK-069b).

## Criterios de aceptacion

- [x] `review` en `Local` guarda el informe validado en la rama de estado; prosa o sin evidencia, rechazo sin escribir
- [x] Config ilegible o marca `Local` con `revisor_id` da rechazo; esquemas de config y de hallazgos al dia

## Resultado

**Implementado** (5df3a6ca, 74c82bb7):
- Clave `modo_revision` (`ci` | `local`, por defecto `ci`) en el primer nivel de `.taskcode/config.yml`: el modo sin puertas solo se activa declarandolo; sin la clave, con puertas. `local` con `plataforma.revisor_id` distinto de 0 se rechaza al leer la config (`config-invalida`, `config/validar.rs::cruzadas`). Tope de claves de 14 a 15, con adenda en el ADR F1-11.
- `revision::modo(&Result<Config, Informe>) -> Result<Modo, Informe>` (`Ci { origen }` | `Local`) como fuente unica del modo; el filtro `revisor_id != 0` de `review` pasa ahi. Helpers `config::falta` y `config::o_suelo_con_aviso`.
- `tc2 review TASK-NNN --informe <dir>`: en modo `local` empuja, abre el PR, pasa a `en-revision` y guarda por `GuardarRevision` el informe de `hallazgos veredicto` en `revision-ia-<sha12>.json` (sha = head de la rama), con `revision-ia=local`. Rechazos antes de empujar y sin escribir: config ilegible (su informe), modo `ci` (`revision-no-local`), salida que no es de `veredicto` (`informe-invalido causa=sin-check|grande|no-es-veredicto|aceptado-invalido|no-casa`).
- Lectura del check extraida a `hallazgos::aceptados_de_check`, compartida por el adaptador de GitHub y `hallazgos::orden::leer_salida_veredicto(dir)`; exige evidencia completa y que el titulo case.
- `InformeTarea.origen` (`ci` | `local`), escrito solo si es `local` (el de CI sale igual que antes); `hallazgos.schema.json` lo declara opcional y avisa de la version minima para leer un informe local. Esquema de config, i18n es/en y `docs/referencia{,.en}.md` al dia.
- 5 mutaciones en rojo (sin `evidencia_completa`; sin la validacion cruzada local + revisor; error de config colapsado a `Ci`; sin `InformeTarea::local`; config ilegible como suelo).
- `cargo xtask verificar --perfil rapida` en verde (1008 tests).

**Revision ronda 1** (rust-wasm-reviewer y code-quality-reviewer, aprobada; sin CRITICO ni IMPORTANTE; MENORES aceptados por ciclo corto):
- rust MEN-1: la puerta 4D de `finish` no mira `origen`; un informe `local` viejo la satisface si la base pasa despues a `ci`. Pasa a TASK-209c (`finish` lee `origen`).
- rust MEN-2 y MEN-3: sin test propio el endurecimiento de `aceptados_de_check` en la lectura del check de CI y la comprobacion `ronda_de_titulo` de `leer_salida_veredicto` (mutacion superviviente). Los tests van en TASK-209c.
- rust MEN-4: `tc2 hallazgos ronda` sigue con su propio parseo de `raw_details` (ya anotado en desviaciones); aceptado.
- rust MEN-5: el informe local no se vincula al commit ni a la tarea; riesgo ya aceptado en el plan.
- calidad MEN-1 a MEN-3: fila F2-7 del plan general desfasada (13 claves; son 15), orden de las adendas en la cabecera del ADR F1-11, prosa en la linea de uso de `review`. Aceptados.
- El aviso de 13 definiciones casi identicas de `taskctl review` es un falso positivo (mismo molde trivial de `match`).

**Desviaciones**: el nombre y el nivel de la clave (`modo_revision`, primer nivel: dentro de `plataforma` obligaria a declarar `proveedor` y `api`). La config ilegible solo rechaza con `--informe`; sin el, `review` sigue como antes (suelo `ci` con aviso), para no bloquear el PR que arregla una config rota. `aceptados_de_check` exige ahora evidencia completa tambien al leer el check de GitHub. El subcomando `hallazgos anterior` mantiene su propio parseo de `raw_details` (no nombrado en el plan). `review <id-malo> extra` da `id-invalido` en vez de `argumentos-de-mas`. Hasta la parte b, `auto` en modo `local` se para con `revision-ia-sin-leer`; «auto no acaba en sin-revisor» es de la parte b.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T22:47:37Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T22:57:34Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T22:57:35Z | start | automatico | persona | 0.22.0 |
| 2026-12-17T00:06:35Z | review | automatico | persona | 0.22.0 |
| 2026-12-17T01:25:04Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T22:54:19Z | diseno | agente:aacc5ca92d3e1bdfc,a25312ec0a6a41ab6,a20df500a5a47b011,a18eeff84c5e0d224 | 96 | 249346 | 1907958 | 43500 | 73 | 2200900 | - | - |
| 2026-12-17T00:06:35Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 12 | 7369 | 1426713 | 3891 | 0 | 1437985 | - | - |
| 2026-12-17T00:06:35Z | implementacion | agente:a253b0aae2bca8559 | 216 | 905609 | 22035392 | 88420 | 14 | 23029637 | - | - |
| 2026-12-17T00:47:45Z | revision | agente:a1dffa28809f6d6e2 | 142 | 184072 | 10189092 | 34028 | 6 | 10407334 | 1 | rust-wasm-reviewer |
| 2026-12-17T00:47:45Z | revision | agente:a65687e02c3b9ae8e | 34 | 102034 | 1433603 | 8312 | 1 | 1543983 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 74c82bb7
- code-quality-reviewer — 74c82bb7
- 4D — 74c82bb7: helper buscado (lectura del check de GitHub extraida a `hallazgos::aceptados_de_check` y compartida; `config::falta` reutilizado en `de_base_o_suelo`), usos buscados (filtros `revisor_id != 0` de revision y puertas; lectores de `revision-ia-*`), criterios citados (los de la parte a), 5 tests mutados

## Duracion

- Estimada: 140 min
- Real (de la rama abierta al cierre con merge, sin pausas): 147 min
- Paso de la hora: 147 min reales frente a 140 estimados
- Cierre (finish): 2222 s, de 2026-12-17T00:48:02Z a 2026-12-17T01:25:04Z
