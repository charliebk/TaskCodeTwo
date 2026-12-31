---
formato: 2
id: "TASK-296"
titulo: "T-A confirmacion remota: detector de credenciales de persona y fallo cerrado de --confirmar github"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-296-t-a-confirmacion-remota-detector-de"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:secreto", "puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:secreto", "puertas-seguridad:palabra:token"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:secreto", "puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "diluvio:1483/1400"]}
estimacion:
  calculada: "2026-12-31T10:53:54Z"
  nivel: "carril+complejidad+tamano"
  n: 13
  por_fase: {implementacion: [69, 83], rondas: [0, 0], cierre: [17, 59]}
  total: [86, 141]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2026-12-31"
dependencias: []
---
## Objetivo

ADR F11-3 (TASK-295), D7 y T-A: tc2 doctor avisa (entorno credenciales-persona) y --confirmar github falla cerrado con credencial-de-persona-en-maquina si hay credenciales de charliebk con escritura en PR (gh con scope clasico de escritura, TC2_TOKEN_PERSONA en HKCU\Environment o perfiles, GH_TOKEN/GITHUB_TOKEN persistentes; nombres del administrador de credenciales sin leer secretos). Incluye R295-N1: declarar y medir el limite con PAT fine-grained (sin scopes en gh auth status). Comprobar que --confirmar so sigue funcionando con un PAT fine-grained de lectura y que un commit por API con ese PAT no sale como committer persona verificado.

## Criterios de aceptacion

- [ ] doctor avisa y --confirmar github rechaza sin crear PR con cada credencial nombrada en D7 (tests)
- [ ] Limite del PAT fine-grained declarado en el ADR F11-3 y medida de --confirmar so con PAT de lectura

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 7fbad5d2: helper buscado (salida_de y constantes movidas de hello a sistema; host_de_origin, TOKENS_GH, Rol::Persona, grupo_propio y esperar_con_plazo reutilizados), usos buscados (7 llamadas de sacar_confirmar, 8 construcciones de Entorno, LANZAN_PROCESOS), criterios citados (D1-D10 y criterio 1), 25 tests mutados
- 4D ronda 2 — 36490922: helper buscado (sistema::existe reutilizado para findstr por fichero; etiquetas_de quitado), usos buscados (perfiles_con en SondasDelSistema y dobles de tests/doctor.rs, brazos de --confirmar en approve y finish), criterios citados (R1-NOASCII, R1-UTF16, R1-SOMBRA, R1-ENRUTADO, R1-SISTEMA), 19 tests mutados
- 4D ronda 3 — edd29cc2: helper buscado (existe_con con dir opcional, sin duplicar existe), usos buscados (en_registro, mirar_perfiles y test de ping), criterios citados (R2-FINDSTR-ANSI y R2-TEST-ORIGIN), 7 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-31T04:46:15Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-31T04:57:50Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-31T10:53:54Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-31T12:06:47Z | review | automatico | agente | 0.1.0-rc.1 |
