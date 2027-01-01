---
formato: 2
id: "TASK-246"
titulo: "F11-9c Lote de aprobar y cerrar por POST desde el panel"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "seguridad"]
complejidad: "alta"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-246-f11-9c-lote-de-aprobar-y-cerrar-por-post"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-unificador"], reglas: ["M06", "S02", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M06"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M06", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/estado/cerrojo.rs", "desviacion:crates/tc2/src/i18n/catalogo/panel.rs", "desviacion:crates/tc2/src/i18n/catalogo/plan.rs", "diluvio:1747/1700"]}
estimacion:
  calculada: "2026-12-25T21:14:59Z"
  nivel: "carril"
  n: 16
  por_fase: {implementacion: [72, 135], rondas: [0, 0], cierre: [54, 91]}
  total: [131, 213]
  agente: null
tokens_diseno: 9006137
tokens_implementacion: 37702120
tokens_revision: 8175005
creado: "2026-12-21"
actualizado: "2026-12-26"
dependencias: ["TASK-245"]
---
## Objetivo

Parte c de la TASK-223 (plan en tareas/TASK-223/planificacion/plan-final.md, Troceo, Parte c): POST con Origin obligatorio, lote con una confirmacion y trabajo asincrono, cerrojo de un escritor, revalidacion de la version del plan y adenda al ADR de la TASK-129.

## Criterios de aceptacion

- [ ] POST sin Origin propio responde 403 y la rama de estado no cambia (test)
- [ ] Un lote de N tareas pide una confirmacion y deja N commits; con fallo en una se para e informa por tarea (test)
- [ ] Un plan cambiado entre la bandeja y la confirmacion se rechaza (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado el lote de approve desde el panel con una confirmacion (parte c de la TASK-223), en cuatro commits por partes mas los de clippy y la ronda 2:
- a: `tc2 approve TASK-a TASK-b ... --confirmar so --vistas TASK-a=<v>,...` en un solo proceso: un desafio firmado con la lista (id, version), `MAX_LOTE` = 5, revalidacion de versiones antes del gesto y al sellar, N commits (uno por tarea), parada en el primer fallo con informe por tarea (`no-tocada` en las restantes) y cerrojo del SO `confirmacion.lock`, que tambien toman el `--confirmar so` suelto y `finish --confirmar so`.
- b: la bandeja `pendiente_de_ti` lleva la version del plan; `accion::ejecutar` admite lotes con plazo que crece con N; `panel/trabajo.rs` con trabajo asincrono en memoria, 409 si hay otro en marcha y `desconocido` si el hijo muere tras lanzarse.
- c: `POST /api/v1/trabajos` y `GET /api/v1/trabajos/<id>` solo en `tc2 panel --trabajo`; `Origin` obligatorio y exacto en todo lo que no sea GET/HEAD (403), cuerpo `application/json` (415) de 8 KiB como maximo (413), sin `Transfer-Encoding` (400); el modo trabajo no escribe `panel.json` ni reutiliza un panel vivo.
- d: adenda TASK-246 al ADR F11-1 (11 decisiones con alternativas y motivo, riesgo aceptado de Hello con la cara, guion manual del lote) y referencia regenerada.

Criterios:
- POST sin Origin propio da 403 y la rama no cambia: tests `post_sin_origin_da_403_y_no_lanza_nada` y `post_como_curl_da_403_con_el_servidor_real` (refs iguales con for-each-ref). Cumplido.
- Un lote de N pide una confirmacion y deja N commits; con fallo en una para e informa por tarea: `lote_de_tres_pide_un_desafio_y_deja_tres_commits` y `lote_que_falla_en_la_del_medio_para_e_informa_por_tarea`. Cumplido; nota: "una confirmacion" es un desafio, pero Windows Hello muestra 1+N dialogos porque cada commit se firma (decision por defecto documentada en la adenda).
- Plan cambiado entre la bandeja y la confirmacion se rechaza: `plan_cambiado_tras_la_bandeja_rechaza_el_lote_entero` y `la_version_confirmada_es_la_que_sella_el_hijo`. Cumplido.

Decisiones por defecto tomadas con lo recomendado (revisables por Carlos): lote solo de approve (finish fuera por irreversible), tope 5, no se trocea (motivo en el plan).

Revision (modo local, 2 rondas):
- Ronda 1 (cc6ecf9f): H1 IMPORTANTE el hijo muerto por plazo o sin linea dejaba todas las tareas en "error" aunque pudo publicar (reproducido); H2 MENOR 413/400/415 sin test; H3 MENOR sin test del borde de 5; H4 MENOR `no-pendiente` sin test; H5 MENOR el cerrojo de finish sin test.
- Ronda 2 (2d14bb3c): H1 cerrado (3 mutantes en rojo); H2-H5 con tests nuevos y sus 10 mutantes en rojo. Nuevo N1 MENOR (trabajo.rs:212): si `try_wait` falla tras lanzar el hijo, las tareas salen "error" en vez de "desconocido"; razonado, no reproducido, ruta rara. Veredicto verde.
- No corregidos (MENOR): N1, a seguimiento.

Seguimientos dados de alta: TASK-258 (finish por POST con N=1 y punta de rama exigida), TASK-259 (trailers Origen y Lote), TASK-260 (rechazar lotes con Hello facial).

Divergencias con el plan: el bucle del lote vive en `plan::aprobar_lote_confirmado` (solo approve); formato de lineas dentro del contrato F1-4 (`approve rechazada ... motivo=no-tocada` y cierre `approve <resultado> lote=N hechas=k`); `finish` con varios IDs sigue en `argumentos-de-mas`. El guion manual del lote (contar dialogos reales con Hello) no se ha ejecutado: necesita a Carlos delante del equipo; queda para el primer uso real del panel en modo trabajo.

## Autorrevision

- 4D — cc6ecf9f: helper buscado (Desafio y quien_confirmado, version_del_plan, paso_aprobar_version, Cerrojo::tomar extendido con tomar_en, MAX_LOTE frente a MAX_HITO, accion::ejecutar, leer_peticion/responder/origin_valido extendidos, con_quien/guardar_plan/preparar_hito extendidos), usos buscados (Desafio::nuevo en plan, terminar y tests; transicion y de_una_tarea en lib.rs; PLAZO y accion::ejecutar; include_str de panel sustituido por read_dir), criterios citados (C1 POST sin Origin 403 y rama sin cambios; C2 un desafio, N commits y parada con informe por tarea; C3 plan cambiado rechazado antes del gesto y al sellar), 9 tests mutados
- 4D ronda 2 — 2d14bb3c: helper buscado (Bloqueado/terminado/id_de de trabajo::tests, post/contexto de servidor::tests extendido con post_de, Varias de accion::tests, pedir/pedir_con de panel_servidor, tomar_confirmacion reutilizado en terminar.rs, lote_confirmado/blob_de de aprobar.rs), usos buscados (motivos sin-respuesta/sin-linea solo los produce accion::ejecutar; los tres topes MAX_LOTE en accion, post_trabajo y validar_lote; tomar_confirmacion en approve y finish), criterios citados (C1 defensa del POST 413/400/415; C2 tope, no-pendiente, un escritor e informe por tarea con desconocido; plan paso 7 y decisiones 5, 7, 10 y 11 de la adenda), 9 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 72 | 81 | 9 | 0.11 | 0.89 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 54 | 76 | 22 | 0.29 | 0.71 |
| total | 131 | 157 | 26 | 0.16 | 0.84 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-25T19:51:15Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-25T20:02:37Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-25T21:14:59Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-25T22:41:40Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T00:11:58Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-26T00:11:58Z | diseno | agente:a769e34c38a4df0bd | 38 | 162112 | 2101389 | 20398 | - | 2283937 | - | - |
| 2026-12-26T00:11:58Z | diseno | agente:a4b3e3069f69f71fc | 44 | 179011 | 2529322 | 31001 | - | 2739378 | - | - |
| 2026-12-26T00:11:58Z | diseno | agente:ac1cb3809ba86b49e | 52 | 177466 | 3208779 | 27883 | - | 3414180 | - | - |
| 2026-12-26T00:11:58Z | diseno | agente:a5d5828819f8c96df | 12 | 99550 | 448324 | 20756 | - | 568642 | - | - |
| 2026-12-26T00:11:58Z | implementacion | agente:a087e0489d53798df | 250 | 809987 | 36742942 | 148941 | - | 37702120 | - | - |
| 2026-12-26T00:11:58Z | revision | agente:a3a30f1e5dcfc2c02 | 64 | 222244 | 5430755 | 27814 | - | 5680877 | - | - |
| 2026-12-26T00:11:58Z | revision | agente:a82413d516ed361cb | 52 | 115015 | 2361498 | 17563 | - | 2494128 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a087e0489d53798df | claude-opus-5-5 |
| agente:a3a30f1e5dcfc2c02 | claude-opus-5-5 |
| agente:a4b3e3069f69f71fc | claude-opus-5-5 |
| agente:a5d5828819f8c96df | claude-opus-5-5 |
| agente:a769e34c38a4df0bd | claude-opus-5-5 |
| agente:a82413d516ed361cb | claude-opus-5-5 |
| agente:ac1cb3809ba86b49e | claude-opus-5-5 |
