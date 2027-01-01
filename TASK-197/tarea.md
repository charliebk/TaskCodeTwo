---
formato: 2
id: "TASK-197"
titulo: "Valor por defecto de confianza_incluye (IMP-2 de TASK-190)"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-197-valor-por-defecto-de-confianza-incluye-i"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-22T08:11:10Z"
  nivel: "carril+complejidad+tamano"
  n: 7
  por_fase: {implementacion: [65, 107], rondas: [0, 0], cierre: [73, 85]}
  total: [141, 178]
  agente: null
tokens_diseno: 1417359
tokens_implementacion: 22687299
tokens_revision: 5044255
creado: "2026-12-13"
actualizado: "2026-12-22"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar el limite aceptado en TASK-190: una orden que nombra un fichero ejecutable que no es el que corre (python -m x tools/otro.bat) se confia sin el codigo de x. Decidir y aplicar un valor por defecto de confianza_incluye (p. ej. todo el arbol versionado o los directorios de la orden) que cubra lo que se ejecuta sin romper la verificacion de PR.

## Criterios de aceptacion
- [ ] Con el valor por defecto, python -m chequeo tools/otro.bat con chequeo.py cambiado da confianza=cambiado y no ejecuta nada (caso SEG en fixtures/inyeccion/casos.json)
- [ ] Un PR que solo cambia codigo bajo prueba (no lo que ejecuta la orden) sigue verificandose sin volver a confiar, o el ADR F1-8 documenta por que no (decision con alternativas)
- [ ] docs/ci/verificacion-reutilizable.md y la adenda TASK-190 de F1-8 describen el valor por defecto

## Autorrevision

- 4D — ac382620: helper buscado (candidatos y por_nombre de cierre.rs, troceo sacado a tokens()), usos buscados (sin-ejecutable, CIERRE_VACIO, por_nombre, nombra_ejecutable), criterios citados (1-3 del plan), 6 tests mutados (1 equivalente)
- 4D ronda 2 — 2b4bc2c0: helper buscado (SCRIPT y clave_busqueda existentes, insuficiente de mod.rs), usos buscados (cierre-vacio, sin-ejecutable, por_modulo, PATHEXT), criterios citados (H1-H7 de la ronda 1), 5 tests mutados

## Resultado

Implementado el valor por defecto de `confianza_incluye` como regla implicita del cierre de confianza (`crates/tc2/src/confianza/cierre.rs`): cada nombre desnudo de la orden (`chequeo`, tambien con `./` o `.\` inicial) suma al cierre los scripts versionados de la raiz con ese nombre sin extension, con las extensiones de `SCRIPT` y las de PATHEXT de Windows (com, exe, vbs, vbe, jse, wsf, wsh, msc). Solo se aplica a la orden (no al texto de los scripts), sin distinguir mayusculas en Windows y macOS, y siempre se suma a lo declarado. `cierre-vacio` se decide sin contar lo que entra por modulo (`Cierre::vacio_sin_modulos`, usado por `insuficiente`), asi que una coincidencia casual no salva un glob mal escrito. No cambian `nombra_ejecutable`, `sin-ejecutable`, el esquema, `huella()` ni `VERSION_ALMACEN`; las confianzas cuyo cierre crece pasan a `cambiado` (fallo cerrado). Caso SEG-12; documentado en docs/ci/verificacion-reutilizable.md y en la adenda TASK-197 del ADR F1-8 (alternativas descartadas: todo el arbol y directorios de la orden).

Criterio 2: un PR que solo cambia codigo bajo prueba sigue verificandose sin volver a confiar (test `un_cambio_fuera_del_cierre_por_modulo_no_pide_volver_a_confiar`).

Verificacion `tc2 verificar --perfil rapida` en verde en las dos rondas (2868 s y 2420 s). Mutantes: 6 en la implementacion (1 equivalente) y 5 en la ronda 1; el revisor repitio los suyos y en la ronda 2 mueren todos.

Revision por pares (rust-wasm-reviewer):
- Ronda 1 rojo: H1 IMPORTANTE (una palabra de la orden que casa por azar con un script de la raiz evitaba `cierre-vacio` con un `confianza_incluye` mal escrito), H5 IMPORTANTE (cmd resuelve `.\chequeo` por PATHEXT: un `chequeo.exe` añadido no cambiaba el cierre), H2 y H3 MENOR (sin test de que no se aplica al texto de los scripts ni de mayusculas), H6 y H7 MENOR (textos de la guia y del ADR). Corregidos en 2b4bc2c0 (toca `confianza/mod.rs`, desviacion aceptada del plan).
- Ronda 2 verde. Aceptados sin corregir (ciclo corto):
  - H4: `python -mchequeo` deja fuera `chequeo.py` (residuo documentado en el ADR, igual que la sombra de un paquete `chequeo/` frente a `chequeo.py`).
  - R2-1: el doc-comment de `insuficiente` (`confianza/mod.rs:254`) lleva un `\n` literal.
  - Residuo anotado: un PATHEXT personalizado de la maquina (p. ej. `.RB` antes de `.BAT`) no se cubre.
- No verificado: la rama unix (`sh`) y macOS de los tests; el presupuesto de 1 s del hook.
- Fuera de alcance: que `tc2 confiar` no exija a la persona (TASK-247).

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 65 | 90 | 25 | 0.28 | 0.72 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 73 | 90 | 17 | 0.19 | 0.81 |
| total | 141 | 180 | 39 | 0.22 | 0.78 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T07:14:35Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T07:22:46Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-22T08:11:10Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T10:55:26Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T14:46:02Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-22T14:46:02Z | diseno | agente:a1d903a13729f779b | 26 | 75244 | 556167 | 10109 | - | 641546 | - | - |
| 2026-12-22T14:46:02Z | diseno | agente:a59dfe09a46dc217a | 22 | 71358 | 445887 | 9866 | - | 527133 | - | - |
| 2026-12-22T14:46:02Z | diseno | agente:aa8d8f0255cb90e57 | 16 | 39534 | 198415 | 10715 | - | 248680 | - | - |
| 2026-12-22T14:46:02Z | implementacion | agente:adf2201818fb0b980 | 264 | 380457 | 22230365 | 76213 | - | 22687299 | - | - |
| 2026-12-22T14:46:02Z | revision | agente:a4e418086d31b12b0 | 82 | 885854 | 4116004 | 42315 | - | 5044255 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a1d903a13729f779b | claude-opus-5-5 |
| agente:a4e418086d31b12b0 | claude-opus-5-5 |
| agente:a59dfe09a46dc217a | claude-opus-5-5 |
| agente:aa8d8f0255cb90e57 | claude-opus-5-5 |
| agente:adf2201818fb0b980 | claude-sonnet-5-5 |
