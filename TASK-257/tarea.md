---
formato: 2
id: "TASK-257"
titulo: "Windows Hello con la cara: presencia sin intencion en --confirmar so"
tipo: "fix"
sprint: 11
etiquetas: ["seguridad"]
complejidad: null
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-257-windows-hello-con-la-cara-presencia-sin"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-30T20:06:13Z"
  nivel: "carril"
  n: 20
  por_fase: {implementacion: [64, 106], rondas: [0, 0], cierre: [27, 81]}
  total: [129, 178]
  agente: null
tokens_diseno: 7572615
tokens_implementacion: 10664527
tokens_revision: 2809016
creado: "2026-12-25"
actualizado: "2026-12-30"
dependencias: []
---
## Objetivo

Seguimiento de la TASK-245: con Windows Hello Face el dialogo de --confirmar so se acepta solo si la persona esta delante de la camara. Documentarlo en la adenda TASK-245 del ADR F11-1 como riesgo aceptado por Carlos, que tc2 doctor avise si Hello tiene reconocimiento facial, y recoger los MENOR H3 (mutante tty en lib.rs), H4 (gh por PATH) y M-R3-1 (comentario sobre la tuberia openssh-ssh-agent) de la TASK-245.

## Criterios de aceptacion

- [ ] La adenda del ADR F11-1 recoge que con la cara el gesto es presencia, no intencion, y la decision de Carlos
- [ ] tc2 doctor avisa cuando Windows Hello tiene un sensor facial activo (test)
- [ ] H3, H4 y M-R3-1 de la TASK-245 corregidos o descartados con motivo

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

- Implementado (7b367a77, 67ff3077): modulo `doctor/hello.rs` con el aviso `entorno hello aviso motivo=cara-es-presencia inscrita=<si|no|desconocido>` (lee WinBio con `reg.exe` y el SID con `whoami.exe`, rutas absolutas de System32, plazo de 10 s, solo lectura; declarado en `LANZAN_PROCESOS`); puerto `hello` en `doctor::Entorno`; `lector_hello` solo en Windows. H3 corregido con `resolver_tras_el_gesto` y test. H4 y M-R3-1 descartados con motivo (D8, D10) y doc corregida en `lib.rs`, `presencia.rs` y el ADR. Nota TASK-257 en la adenda TASK-245 del ADR F11-1 con la decision de Carlos del 2026-12-25 (riesgo aceptado) y la medida.
- Medida del 2026-12-30 (solo lectura) en el equipo de la parada 2: `FaceBioUnitConfigured=0x0`, `AvailableFactors=0x0`, sin `AccountInfo` del usuario, ningun dispositivo Biometric, evento 5702 «PIN = true, biometrico = false». Hello solo tiene PIN: la aceptacion sin pulsar de la TASK-245 no la explica la cara. `tc2 doctor` da `entorno hello ok` aqui.
- Tests: `t257_factores_y_hallazgo_de_hello`, `t257_doctor_avisa_de_la_cara_con_el_lector`, `t257_doctor_mira_hello_solo_en_windows`, `t257_resolver_tras_el_gesto_va_con_terminal`. 8 de 8 mutantes del implementador muertos.
- Verificacion: la primera salio en rojo por `i18n::guarda::ningun_literal_fuera_del_catalogo` (dos `Err` con prosa en `hello.rs`); corregido en 67ff3077; la segunda en verde (3025 s).
- Revision rev1: verde, 0 CRITICO, 0 IMPORTANTE. MENOR aceptados sin corregir (ciclo corto): R1, ningun test fija que `orden_doctor` pase el lector (mutante `hello: None` vivo); R3, `reg.exe` con acceso denegado (codigo 1 y stdout vacio) daria `ok` en vez de `no-comprobado` (no reproducido). Tambien sin corregir, rechazados por el validador por formato pero ciertos: R2, `salida_de`/`BiometriaDelSistema` sin test; R4, no se fija que `FaceBioUnitConfigured` y `AvailableFactors` se lean solo en su clave.
- Hallazgos no corregidos ademas: la senal de WinBio no se ha validado en un equipo con cara; el iris (`0x10`) no avisa (D4); el ADR mantiene en las lineas 457 y 464 la redaccion antigua que la nota matiza; la premisa de la TASK-245 («sensor activo») probablemente salio del sensor virtual `Bootstrap`.
- Seguimiento (D11): dada de alta la TASK-293 «Hello acepto la firma -sk sin gesto en un equipo solo con PIN: reproducir y explicar» (etiqueta seguridad).

## Autorrevision

- 4D — 67ff3077: helper buscado (ejecutar_con_limite, patron de hallazgo_git y puerto opcional de doctor::Entorno, resolver_quien_con reutilizado en resolver_tras_el_gesto), usos buscados (seis construcciones de Entorno, LANZAN_PROCESOS, guarda de literales), criterios citados (adenda del ADR, aviso de doctor, H3/H4/M-R3-1), 8 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 64 | 64 | 0 | 0.01 | 0.99 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 27 | 11 | 16 | 1.40 | 2.40 |
| total | 129 | 76 | 53 | 0.71 | 1.71 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T19:54:07Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T20:05:39Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T20:06:13Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T21:16:17Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T21:27:31Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-30T21:27:31Z | diseno | agente:ac823284f4d8c7857 | 108 | 214632 | 7304400 | 53475 | - | 7572615 | - | - |
| 2026-12-30T21:27:31Z | implementacion | agente:acf77e5e387af561d | 138 | 205434 | 10416604 | 42351 | - | 10664527 | - | - |
| 2026-12-30T21:27:31Z | revision | agente:a3d91cd56a453f118 | 44 | 149419 | 2637867 | 21686 | - | 2809016 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a3d91cd56a453f118 | claude-opus-5-5 |
| agente:ac823284f4d8c7857 | claude-opus-5-5 |
| agente:acf77e5e387af561d | claude-opus-5-5 |
