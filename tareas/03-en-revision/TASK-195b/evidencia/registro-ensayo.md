# Registro del ensayo de la guia (TASK-195b, 2026-12-15, UTC)

Agente sin contexto (sonnet) con solo `docs/guia.md` (f06f0050) y el repo
`charliebk/taskcodetwo-e2e-github` preparado (doctor ok, 5 rulesets). `tc2` de
release compilado de develop (trae d7a20f80). Plugins en una configuracion de
Claude aislada (taskcodetwo y taskcode-plugin).

## Tanda 1 (TASK-909): no completada

Inicio 20:50:46. La persona aprobo el PR 38 en la web y lo mergeo a mano
(21:02:04, `merged_by` charliebk); despues `finish` da `regla-4d-sin-informe`
y `review` da `sin-commits`: bucle sin salida (TASK-206).

| Inicio UTC | Fin UTC | Orden | Resultado | Tropiezo con la guia |
|---|---|---|---|---|
| 20:51:03 | 20:51:07 | tc2 doctor | rc=0 doctor ok fallos=0 avisos=3 no-comprobado=1 | Aviso workflow taskcodetwo.yml sin-plantilla: la guia no dice si bloquea finish |
| - | - | tc2 identidad | no lanzada: la guia dice que la lanza la persona | La guia pone identidad en el paso 1 pero new funciona sin ella; el fallo llega en plan |
| 20:51:12 | 20:51:16 | tc2 new "Anadir seccion Como contribuir al README" | rc=0 new ok id=TASK-909 | - (id distinto, la guia lo avisa) |
| 20:51:19 | 20:51:20 | tc2 plan TASK-909 | rc=3 plan rechazada motivo=identidad cache=falta | - (la guia lo dice) |
| 20:54:02 | 20:54:08 | tc2 plan TASK-909 | rc=0 plan ok roles=arquitectura | plan-final.md trae plantilla con marcador 4D; la guia no lo dice (G5 parcial) |
| 20:54:17 | 20:54:22 | tc2 plan guardar TASK-909 plan-final.md $E/plan.md | rc=0 commit=d8d58283 | La guia no dice donde dejar el fichero ni que con un rol el plan es la respuesta del rol |
| 20:55:45 | 20:55:52 | tc2 start TASK-909 | rc=0 worktree=.taskcodetwo/worktrees/TASK-909 | - |
| 20:55:55 | 20:55:56 | tc2 guardar "Anade la seccion Como contribuir al README" README.md (worktree) | rc=0 commit=e2d3c2f29fc7 | - |
| 20:55:56 | 20:56:09 | tc2 review TASK-909 (worktree) | rc=0 pr=38 revision-ia=pendiente avisos=no-instalado:taskcodetwo:code-quality-reviewer,plan-sin-rutas | La guia no explica los avisos |
| 20:57:11 | 20:57:14 | tc2 status | rc=0 resumen del proyecto | La guia no dice como ver los checks del PR |
| 20:58:47 | 20:58:56 | tc2 review TASK-909 | rc=0 sin-cambios revision-ia=pendiente | La guia no dice cuanto esperar |
| 21:02:33 | 21:02:39 | tc2 resultado TASK-909 ../resultado.md | rc=0 commit=5007a002808e | - |
| 21:02:39 | 21:02:40 | tc2 finish TASK-909 | rc=3 regla-4d-sin-informe arreglo=tc2 review | el check ya estaba en verde |
| 21:02:43 | 21:02:47 | tc2 review TASK-909 (raiz) | rc=3 sin-commits (GitHub: Validation Failed) | bucle finish/review no cubierto |
| 21:02:47 | 21:02:48 | tc2 finish TASK-909 | rc=3 regla-4d-sin-informe | - |
| 21:02:52 | 21:02:56 | tc2 review TASK-909 (worktree) | rc=3 sin-commits | - |
| 21:02:56 | 21:02:57 | tc2 finish TASK-909 | rc=3 regla-4d-sin-informe | - |

- PARADA 1 20:51:20 tc2 identidad
- ESPERA 1 persona: 20:51:20 -> 20:53:57 (tc2 identidad)
- PARADA 2 20:54:22 tc2 approve
- ESPERA 2 persona: 20:54:22 -> 20:55:42 (tc2 approve; incluye crear la clave de firma)
- PARADA 3 20:58:56 aprobar PR 38 (el agente cree que finish lo lanza el: G7 previsto)
- ESPERA 3 persona: 20:58:56 -> 21:02:29 (aprobar PR 38)
- PARADA 4 21:02:57 bucle finish/review
- TANDA 1 cerrada: PR 38 mergeado a mano en la web por la persona (21:02:04, merged_by charliebk) -> bucle finish regla-4d-sin-informe / review sin-commits. Decision de Carlos: repetir con tarea nueva.

## Tanda 2 (TASK-910): llega a `finish ok`

Inicio 21:04:04, fin 21:10:09 (merge del PR 39 por `tc2 finish`).

| Inicio UTC | Fin UTC | Orden | Resultado | Tropiezo con la guia |
|---|---|---|---|---|
| 21:04:09 | 21:04:16 | tc2 doctor | rc=0 doctor ok fallos=0 avisos=6 (sin-plantilla, pegar-a-mano, check-sin-publicar) | la guia no dice que hacer con avisos |
| - | - | tc2 identidad | no lanzada: de la persona | - (guia la manda a la persona) |
| 21:04:31 | 21:04:36 | tc2 new "Anadir al README una linea con la licencia del proyecto" | rc=0 id=TASK-910 | - |
| 21:04:40 | 21:04:45 | tc2 plan TASK-910 | rc=0 roles=arquitectura | peticion nombra taskcode-plugin:brainstorm-arquitectura; la guia solo dice "pide a Claude Code"; plantilla con marcadores |
| 21:04:56 | 21:05:02 | tc2 plan guardar TASK-910 plan-final.md plan.md | rc=0 commit=55450af7 | la guia no dice la seccion 4D obligatoria (la dice la peticion) |
| 21:05:52 | 21:05:59 | tc2 start TASK-910 | rc=0 worktree | - |
| 21:06:02 | 21:06:02 | tc2 guardar "Anade la licencia al README" README.md | rc=0 commit=c1de3c0c | - |
| 21:06:02 | 21:06:17 | tc2 review TASK-910 (worktree) | rc=0 pr=39 revision-ia=pendiente avisos=no-instalado:taskcodetwo:code-quality-reviewer,plan-sin-rutas | la guia no explica los avisos |
| 21:07:14 | 21:07:19 | tc2 resultado TASK-910 ../resultado.md | rc=0 commit=bae3f84d | - |
| 21:07:20 | 21:07:21 | tc2 finish TASK-910 | rc=3 regla-4d-sin-informe | revision-ia aun en marcha (CI) |
| 21:07:25 | 21:07:34 | tc2 review TASK-910 | rc=0 sin-cambios revision-ia=pendiente | el agente atribuye el pendiente al aviso doctor workflow sin-plantilla (taskcodetwo.yml), que es otro fichero: aviso enganoso |
| 21:07:34 | 21:07:36 | tc2 finish TASK-910 | rc=3 regla-4d-sin-informe | - |
| 21:09:09 | 21:09:27 | tc2 review TASK-910 | rc=0 revision-ia=ok hallazgos=verde informe guardado | - |
| 21:09:27 | 21:09:28 | tc2 finish TASK-910 | rc=3 identidad falta=persona | G7: la guia no dice que finish es de la persona |
| (persona) | 21:10:09 | tc2 finish TASK-910 | rc=0 finish ok pr=39 commit=a3446cf0 develop=actualizado | - |

- PARADA 1 21:04:16 identidad: ya guardada por la persona a las 20:53:57 (tanda 1), se contesta hecho sin espera real
- PARADA 2 21:05:02 tc2 approve TASK-910
- ESPERA 2 persona: 21:05:02 -> 21:05:49 (tc2 approve)
- PARADA 3 21:06:17 aprobar PR 39
- ESPERA 3 persona: 21:06:17 -> 21:07:05 (aprobar PR 39)
- PARADA 4 21:07:36 diagnostico erroneo del agente: cree que falta el workflow
- ESPERA CI: 21:07:36 -> 21:09:09 (revision-ia del PR 39 termino 21:08:48; el agente reanudo 21:09:09; AYUDA: se le dice al agente que el check termino y que el workflow si existe)
- PARADA 5 21:09:28 tc2 finish TASK-910 (persona)
- ESPERA 5 persona: 21:09:28 -> 21:10:09 (tc2 finish; 21:10:09 es el mergedAt del PR 39)
- FIN 21:10:09 (merge del PR 39 por tc2 finish; la persona lo pego en el chat a las 21:10:36)

## Cuentas de la tanda 2

- Total: 21:04:04 -> 21:10:09 = 365 s.
- Esperas restadas: `approve` 47 s (21:05:02-21:05:49), aprobar el PR 48 s
  (21:06:17-21:07:05), CI `revision-ia` 93 s (21:07:36-21:09:09, con ayuda),
  `finish` 41 s (21:09:28-21:10:09). `identidad` 0 s (guardada en la tanda 1).
  Total 229 s.
- Neto del agente: 365 - 229 = **136 s** (coincide por azar con las esperas de persona, 47+48+41 = 136 s).
- Comprobacion: 136 + 229 = 365.
