---
formato: 2
id: "TASK-266"
titulo: "Cerrojo de confirmacion por usuario"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-266-cerrojo-de-confirmacion-por-usuario"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-28T12:56:40Z"
  nivel: "carril+complejidad"
  n: 5
  por_fase: {implementacion: [53, 53], rondas: [0, 0], cierre: [8, 45]}
  total: [61, 141]
  agente: null
tokens_diseno: 3996200
tokens_implementacion: 9291524
tokens_revision: 3564525
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: []
---
## Objetivo

confirmacion.lock pasa de por clon a por usuario, para que dos clones no intercalen dialogos de Hello (ADR F11-2, pieza 2).

## Criterios de aceptacion

- [ ] Dos clones a la vez: el segundo sale confirmacion-ocupada sin dialogo (test)
- [ ] El cerrojo se libera al terminar o morir el hijo (test)
- [ ] Un cerrojo huerfano de un proceso muerto no bloquea (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

### Implementado

- `confirmacion.lock` pasa de por clon a por usuario: `<raíz de datos de tc2>/confirmacion.lock` (`%LOCALAPPDATA%\taskcodetwo\` en Windows, `$XDG_CACHE_HOME/taskcodetwo` o `~/.cache/taskcodetwo` en el resto). Sigue siendo el cerrojo del SO (`estado::Cerrojo`, `try_lock`), que se suelta al terminar o morir el proceso.
- La carpeta llega inyectada en `presencia::Confirmacion.carpeta_usuario`; `lib.rs::con_confirmacion` la calcula con `entorno_de_variables().raiz_de_datos()` (helper compartido con `dir_claude`). Sin carpeta, `tomar_confirmacion` falla cerrado (`error`, sin diálogo) con el mensaje `CONFIRMACION_SIN_CARPETA`.
- `Cerrojo::tomar_en` sustituido por `tomar_en_carpeta`; `Entorno::raiz_de_datos` extraída de `confianza::almacen`.
- Texto de `CONFIRMACION_OCUPADA` actualizado («de tu usuario en esta máquina, en este u otro clon»).
- Adenda TASK-266 en el ADR F11-2 (ruta, inyección, fallo cerrado, ficheros viejos inertes, no es frontera de seguridad) y remisión desde F11-1.
- Divergencias del plan: T1b lanza el binario en el mismo clon mientras el propio test sostiene el cerrojo del usuario (prueba el cableado de `lib.rs`; los dos clones reales los cubre T1a); dos helpers de test (`motivo_del_canario`, `firmado_aislado`) para no duplicar; adenda como subsección propia.
- La primera verificación salió en rojo por la guarda de i18n (prosa literal en `presencia.rs`); se pasó al catálogo (`73c6fc57`).

### Evidencia

- Tests nuevos, cada uno mutado (rojo visto y restaurado): T1a dos clones (criterio 1), T1b binario (criterio 1), T2 hijo que termina o muere (criterio 2 y 3), T3a cerrojo huérfano (criterio 3) y el extra de fallo cerrado.
- `tc2 verificar --perfil rapida` en verde (3124 s).
- `%LOCALAPPDATA%\taskcodetwo\confirmacion.lock` no existe antes ni después de los tests; ninguno lanza Windows Hello.

### Revisión

- Ronda 1 (taskcodetwo:code-quality-reviewer): verde, 0 CRÍTICO, 0 IMPORTANTE, 2 MENOR, aceptados sin corregir (ciclo corto):
  - MEN-1 (MENOR): ningún test fija que el cerrojo se tome sin esperar (`Duration::ZERO`); una espera de 3 s sobrevive. El hueco ya existía desde la TASK-246.
  - MEN-2 (MENOR): el comentario de `panel_servidor.rs` dice que el hijo del panel toma el cerrojo en la raíz de la fixture, pero con la clave desechable el hijo no llega a lanzarse; ningún test ejercita el hijo del panel. El código es correcto (`accion::quitada` no filtra `LOCALAPPDATA`).

## Autorrevision

- 4D — 73c6fc57: helper buscado (estado::Cerrojo reutilizado, tomar_en sustituido por tomar_en_carpeta, raiz_de_datos extraida de confianza::almacen, entorno_de_variables compartido con dir_claude), usos buscados (3 llamadas de tomar_confirmacion y 16 literales de Confirmacion), criterios 1-3 citados, 5 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 53 | 60 | 7 | 0.11 | 0.89 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 8 | 9 | 1 | 0.14 | 0.86 |
| total | 61 | 69 | 8 | 0.12 | 0.88 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T12:43:48Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T12:53:17Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-28T12:56:40Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T14:14:36Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T14:23:52Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-28T14:23:52Z | diseno | agente:a8e04cacdac1d40bd | 70 | 149580 | 3811030 | 35520 | - | 3996200 | - | - |
| 2026-12-28T14:23:52Z | implementacion | agente:a1dbdfddd0635d5e0 | 130 | 193896 | 9051430 | 46068 | - | 9291524 | - | - |
| 2026-12-28T14:23:52Z | revision | agente:a607fbbc1c3c36acc | 58 | 152259 | 3396921 | 15287 | - | 3564525 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a1dbdfddd0635d5e0 | claude-opus-5-5 |
| agente:a607fbbc1c3c36acc | claude-opus-5-5 |
| agente:a8e04cacdac1d40bd | claude-opus-5-5 |
