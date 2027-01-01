---
formato: 2
id: "TASK-240"
titulo: "F11-4a Servidor local de tc2 panel: puerto libre, seguridad y pagina estatica"
tipo: "feature"
sprint: 11
etiquetas: ["panel"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-240-f11-4a-servidor-local-de-tc2-panel"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:.gitattributes"]}
estimacion:
  calculada: "2026-12-21T16:36:58Z"
  nivel: "carril"
  n: 6
  por_fase: {implementacion: [53, 70], rondas: [0, 0], cierre: [32, 60]}
  total: [83, 130]
  agente: null
tokens_diseno: null
tokens_implementacion: 23511579
tokens_revision: 1939988
creado: "2026-12-21"
actualizado: "2026-12-21"
dependencias: ["TASK-129", "TASK-130"]
---
## Objetivo

Parte a de la TASK-132 (troceada por la regla de una hora; plan en tareas/TASK-132/planificacion/plan-final.md, seccion Troceo, Parte a): tc2 panel sin --json arranca un servidor local std::net que sirve una pagina estatica embebida con las pestanas Dashboard y Planificacion.

## Criterios de aceptacion

- [ ] tc2 panel abre el navegador en http://127.0.0.1:<puerto> con las pestanas Dashboard y Planificacion (test con el navegador sustituido); si el navegador falla, avisa con la URL y sigue
- [ ] Dos paneles de dos proyectos arrancan a la vez sin choque de puerto, cada uno en un puerto libre que se muestra al arrancar (test); con --puerto N ocupado falla con motivo
- [ ] Solo escucha en 127.0.0.1, solo GET/HEAD (405), valida Host/Origin y token con cookie nombrada por puerto, y una conexion ociosa no bloquea a las demas (test)
- [ ] La pagina va embebida en el ejecutable, funciona sin Node y sin red en tiempo de ejecucion, con tema claro y oscuro y CSP default-src self

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado: `tc2 panel` sin `--json` arranca un servidor local `std::net` (hilo por conexion, `read_timeout`, `Connection: close`) solo en 127.0.0.1, con puerto libre por `local_addr()` o `--puerto N` (falla con el motivo real si esta ocupado), token de 256 bits canjeado por cookie `HttpOnly; SameSite=Strict` nombrada por puerto, comprobacion de `Host` y `Origin`, solo GET/HEAD (405), CSP `default-src 'self'`, `nosniff`, `no-referrer` y MIME cerrado; `panel.json` con reuso del panel vivo solo si coinciden `id` y `nonce`; apertura del navegador (aviso con la URL si falla, `--sin-navegador`); pagina estatica con pestanas Dashboard y Planificacion y tema claro/oscuro; i18n; `docs/referencia.md` regenerada; `.gitattributes` con `eol=lf` para los estaticos. Commits f0bfbfd4, 3c931cda, e98f5f37, 620aafec, 2157020f.

Tests: 15 en `tests/panel_servidor.rs` (C1-C4 y seguridad, con guardian `Drop` de procesos), 3 unitarios en `web.rs` y el test de uso de `tests/panel.rs` reescrito. 23 mutantes del implementador, 22 en rojo; M22 (quitar `fuente::abrir` inicial) sobrevive por redundante.

Verificacion rapida en verde (3231 s).

Divergencias con el plan: costuras de prueba `TC2_PANEL_NAVEGADOR` y `TC2_PANEL_PRUEBA`; `Git::nuevo()` por hilo porque `Git` no es `Send`; id de proyecto = 16 hex del sha256 del directorio comun de git; comparacion en tiempo constante propia (la de `ring` esta obsoleta); se acepta `localhost:<p>` ademas de `127.0.0.1:<p>` en Host/Origin.

Revision ronda 1 (rust-wasm-reviewer, opus): verde, 0 CRITICO, 0 IMPORTANTE, 6 MENOR aceptados por ciclo corto:
- H1 mojibake en 4 comillas de la cabecera de `panel/servidor.rs`: se corrige en la TASK-241, que toca el panel, para no repetir la verificacion por un comentario.
- H2 `localhost:<p>` aceptado en Host/Origin, distinto del plan: no abre DNS rebinding (sigue siendo loopback por nombre); se acepta y queda anotado.
- H3 ningun test fija el `id` en `vivo::confirmado`; H4 sin test del tope `MAX_CONEXIONES`; H5 sin test del 431 por cabecera grande: mutantes sobreviven; se aceptan como defensa en profundidad sin test.
- H6 no se prueban `Fuente016` ni el bind con otro proceso en 0.0.0.0:N: suposiciones del plan que quedan sin verificar.

No verificado: navegador real (solo registrador), Linux/macOS, Hyper-V/WSAEACCES.

## Autorrevision

- 4D — 2157020f: helper buscado (http_mock, comun/verificacion, ring rand, escritura::atomica, huella::en_comun), usos buscados (rama_de_estado y Commit movidos a tests/comun/tareas.rs), criterios citados C1-C4 y seguridad, 23 tests mutados (22 en rojo, M22 sobrevive por redundante)

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 53 | 157 | 104 | 0.66 | 0.34 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 32 | 12 | 20 | 1.58 | 2.58 |
| total | 83 | 169 | 86 | 0.51 | 0.49 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T13:52:42Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T13:54:48Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T16:36:58Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T20:19:39Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T20:32:03Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-21T20:32:03Z | implementacion | agente:a6735d442eff25a29 | 230 | 3606265 | 19806765 | 98319 | - | 23511579 | - | - |
| 2026-12-21T20:32:03Z | revision | agente:a204029a3cdeef4a5 | 34 | 137723 | 1779764 | 22467 | - | 1939988 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a204029a3cdeef4a5 | claude-opus-5-5 |
| agente:a6735d442eff25a29 | claude-sonnet-5-5 |
