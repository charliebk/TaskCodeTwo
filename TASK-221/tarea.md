---
formato: 2
id: "TASK-221"
titulo: "confianza_incluye en la config para confiar en cargo xtask verificar"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "riesgo-alto"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-221-confianza-incluye-en-la-config-para"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-testing", "taskcode-plugin:brainstorm-dominio", "taskcode-plugin:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-testing", "no-instalado:taskcode-plugin:brainstorm-dominio", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:palabra:carril"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:ruta:.taskcode/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-19T18:53:05Z"
  nivel: "repo"
  n: 236
  por_fase: {implementacion: [45, 65], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: 1971950
tokens_implementacion: null
tokens_revision: 2358033
creado: "2026-12-19"
actualizado: "2026-12-19"
dependencias: ["TASK-040b"]
---
## Objetivo

Que tc2 pueda confiar en verificacion.comando (cargo xtask verificar) declarando en .taskcode/config.yml los ficheros que ejecuta; sacado de TASK-040b porque sube el carril a riesgo-alto (planificar con --carril riesgo-alto)

## Criterios de aceptacion

- [ ] confianza_incluye en .taskcode/config.yml con xtask/**, .cargo/** y Cargo.lock, y tc2 confiar verificacion.comando da confiar ok
- [ ] Un cambio en xtask/** invalida la confianza y tc2 verificar la pide de nuevo, comprobado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Una linea de datos en `.taskcode/config.yml`: `confianza_incluye: ['xtask/**', '.cargo/**', 'Cargo.lock', 'Cargo.toml', 'rust-toolchain*', 'crates/distribucion/**']`. Sin cambios en `crates/tc2/src`: se usan tal cual `confianza::estado`, el cierre y el validador de globs.

### Decisiones de Carlos (plan)

- Entera, sin trocear (estimacion 110 min; un unico cambio de configuracion).
- Seis globs: todo lo que compila y ejecuta `cargo xtask verificar` (alias de `.cargo/config.toml`, manifiesto raiz, `--locked`, toolchain y la dependencia `crates/distribucion`), no solo los tres del enunciado.
- Solo la persona ejecuta el `tc2 confiar` real; el agente solo confia en un almacen aislado de pruebas.
- Limite aceptado (F1-8 dec. 5): la confianza cubre al ejecutor, no lo verificado. Un PR que solo toque `crates/**` (tests, `build.rs`) sigue `confiado`, y un fichero nuevo sin versionar no entra en el cierre (`git ls-files`). Sin prueba de fijacion en CI.

### Commits

- `22cdfc68`: la clave con `rust-toolchain.toml`.
- `ce45dcbf`: `rust-toolchain*` (IMPORTANTE R1 de la revision).

### Evidencia (criterios 1 y 2)

Clon aislado en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-221`, con `LOCALAPPDATA`/`XDG_*` propios (nunca el almacen real) y `PATH` sin `cargo`, para que `verificar` no ejecute la suite si la puerta dejara pasar. Solo Windows. Clon y almacen borrados al terminar.

- Linea base (`1e2e3f8e`): `confiar rechazada motivo=sin-ejecutable`, codigo 3.
- C1 (`ce45dcbf`): `confiar ok huella=f3573393d260 ficheros=13`, sin `globs-sin-ficheros`; el almacen trae `xtask/src/main.rs`, `.cargo/config.toml`, `Cargo.lock`, `Cargo.toml`, `rust-toolchain.toml` y `crates/distribucion/`.
- C2a, cambio en `xtask/src/main.rs`: `verificar rechazada confianza=cambiado motivo=sin-confianza`, codigo 3, sin ejecutar nada.
- C2b, cambio en `crates/distribucion/src/fecha.rs`: `cambiado`, codigo 3.
- R1, `rust-toolchain` sin extension versionado (`path = 'herramientas/tc'`): `cambiado`, codigo 3.
- Mutaciones: sin `'xtask/**'` el cambio en `xtask` pasa como `confiado` (y la verificacion intenta lanzar `cargo`); sin `'crates/distribucion/**'`, igual con `distribucion`; con `.cargoo/**`, `confiar ok ... globs-sin-ficheros=.cargoo/**`.

### Revision por pares (local)

- Ronda 1 (`22cdfc68`), revisora `taskcode-plugin:code-quality-reviewer` (tc2 dio `revisoras=[]`; se uso la generica), agente independiente con opus: `aceptados=2`, veredicto rojo.
  - IMPORTANTE R1 (puerta-seguridad): `rust-toolchain.toml` no cubre el fichero legado `rust-toolchain`, que rustup usa con preferencia; reproducido `confiado`. Corregido en `ce45dcbf` con `rust-toolchain*`.
  - MENOR R2 (fidelidad-evidencia): faltaban en la evidencia dos mutaciones del plan (sin `crates/distribucion/**`, `.cargoo/**`). Corregido: anadidas y en verde (arriba).
- Ronda 2 (`ce45dcbf`), misma revisora, revision completa del diff: R1 reproducido ahora `cambiado`; R2 cerrado; `aceptados=0`, veredicto verde; informe `TASK-221/revision/revision-ia-ce45dcbff64b.json`.

### Para Carlos tras el merge

En cada maquina, una vez, y otra vez cada vez que cambie uno de esos ficheros (por ejemplo al subir dependencias, que toca `Cargo.lock`): `tc2 confiar verificacion.comando`.

## Autorrevision

- 4D — 22cdfc68: helper buscado, usos buscados, criterios citados, 2 tests mutados
- 4D ronda 2 — ce45dcbf: helper buscado, usos buscados, criterios citados, 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 1 | 44 | 37.03 | 38.03 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 32 | 4 | 0.13 | 1.13 |
| total | 95 | 33 | 62 | 1.88 | 2.88 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T18:25:34Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T18:52:36Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-19T18:53:05Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T18:54:16Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T19:26:05Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-19T19:26:05Z | diseno | agente:a9009841dfa15c7c8 | 18 | 34043 | 195305 | 5821 | - | 235187 | - | - |
| 2026-12-19T19:26:05Z | diseno | agente:a1c45362d02c518e0 | 26 | 46528 | 422723 | 8320 | - | 477597 | - | - |
| 2026-12-19T19:26:05Z | diseno | agente:aebc5b39137088077 | 30 | 61607 | 598832 | 9543 | - | 670012 | - | - |
| 2026-12-19T19:26:05Z | diseno | agente:a07966e2552a1120b | 22 | 47357 | 347354 | 6429 | - | 401162 | - | - |
| 2026-12-19T19:26:05Z | diseno | agente:a55f132a3fcecfe5b | 12 | 42451 | 135793 | 9736 | - | 187992 | - | - |
| 2026-12-19T19:26:05Z | revision | agente:aca910431243f2578 | 50 | 130872 | 2207139 | 19972 | - | 2358033 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a07966e2552a1120b | claude-opus-5-5 |
| agente:a1c45362d02c518e0 | claude-opus-5-5 |
| agente:a55f132a3fcecfe5b | claude-opus-5-5 |
| agente:a9009841dfa15c7c8 | claude-opus-5-5 |
| agente:aca910431243f2578 | claude-opus-5-5 |
| agente:aebc5b39137088077 | claude-opus-5-5 |
