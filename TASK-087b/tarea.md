---
formato: 2
id: "TASK-087b"
titulo: "Apartar en cascada (parte b de TASK-087)"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 438510
tokens_implementacion: 7145576
tokens_revision: 3531707
creado: "2026-12-01"
actualizado: "2026-12-01"
dependencias: ["TASK-087a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-087 (F4-8 Fallos, presupuesto, reanudacion e informe del lote), partes TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e en la rama feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in.

Una parada de tarea aparta la tarea y sus dependientes del lote y el lote sigue; lo que afecta a todo el lote sigue parando.

## Criterios de aceptacion
- [x] Una parada de tarea anota `apartada` para la tarea y sus dependientes del lote (`depende-de-apartada`) y el lote sigue con la siguiente
- [x] Lo que afecta a todo el lote (entorno, commits ajenos, rama ajena, manifiesto, fallo de plataforma) sigue parando
- [x] Nunca se integra una apartada; con el resto integrado o apartado se abre el PR final, y sin ninguna integrada para con `nada-que-integrar`
- [x] El progreso lista las apartadas del diario junto a las de `fuera`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T09:49:49Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T09:53:42Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T09:53:43Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T10:12:02Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T10:58:12Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T09:53:41Z | diseno | agente:ad33fda547efafdbb | 18 | 70215 | 352164 | 16113 | 12 | 438510 | - | - |
| 2026-12-01T10:11:59Z | implementacion | agente:a11cf1b1d0a153d11 | 74 | 184124 | 5281993 | 39101 | 11 | 5505292 | - | - |
| 2026-12-01T10:12:02Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 8 | 10873 | 1627146 | 2257 | 0 | 1640284 | - | - |
| 2026-12-01T10:26:29Z | revision | agente:a49fdfeaf4ca16497 | 54 | 156984 | 3358258 | 16411 | 3 | 3531707 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 4c4a2d56
- 4D — 4c4a2d56: helper buscado (cierre transitivo en planificar extraido a arrastrar, filtro de_clase compartido), usos buscados (arrastrar en planificar y apartar_o_parar; Anotar solo en lote/mod.rs), criterios citados (C1-C4), 7 tests mutados

## Resultado

**Implementado (F4-8, parte b del troceo aceptado por Carlos).** `tc2 lote` aparta en cascada: `paso::efecto` es la tabla cerrada de la D6 (`sin-verde`→`verificacion-en-rojo`, `tope-de-rondas`→`tope-con-bloqueantes`, `subida-de-carril`→`carril-subio`, `vuelve-a-plan`→`decide-durante-el-lote`, `interferida-rama` e `interferida-cas`); cualquier otro motivo para el lote. El punto unico `apartar_o_parar` (paradas de `tras_auto` e `integrar()`) anota en una sola transaccion (`Anotar` con `Vec<Evento>`) `apartada` para la tarea y `depende-de-apartada` para sus dependientes (`planificar::arrastrar`, extraido y compartido con `planificar`), y el lote sigue; con `Parar` anota `parada`. `siguiente_paso` salta las apartadas y sin ninguna integrada da `NadaQueIntegrar`. El PR final enumera solo las integradas. El progreso une `fuera` y las apartadas del diario y `faltan` ya no cuenta las apartadas.

**Criterios.** C1: `efecto_de_cada_motivo`, `tests/lote.rs::rojo_aparta_con_dependientes_y_sigue`. C2: `lo_del_lote_para` y el bloque de commit ajeno de `nunca_integra_en_rojo_ni_sobre_ajeno`. C3: `siguiente_paso_salta_apartadas` y el bloque en rojo adaptado (apartar y `nada-que-integrar` sin PR). C4: `progreso_con_apartadas`, `faltan_sin_apartadas`. 7 mutantes rojos en la implementacion y 7 de 8 en la revision.

**Revision (1 ronda, rust-wasm).** Aprobada con correcciones: MEN-1 (ningun test ve la escritura de `parada` en la rama `Parar`; hueco previo a la tarea) aceptado: lo cubre la parte c (TASK-087c, `parado_no_avanza_sin_reanudar`), que depende de ese evento.

**Desviaciones del plan.** El bloque `interferida-rama` de `nunca_integra_en_rojo_ni_sobre_ajeno` se quito en vez de reordenarlo (ningun orden permitia comprobar los dos casos); queda cubierto por `rojo_aparta_con_dependientes_y_sigue`. La cascada solo arrastra tareas de `plan.orden`. Si falla la escritura de la cascada, la linea de parar sale con `diario=no-escrito` y el lote se detiene.

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 64 min
- Paso de la hora: 64 min reales frente a 55 estimados
- Cierre (finish): 1892 s, de 2026-12-01T10:26:40Z a 2026-12-01T10:58:12Z
