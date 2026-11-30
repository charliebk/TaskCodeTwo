---
name: auto
description: Modo automatico de TaskCodeTwo (F4-4). Lleva una tarea TASK-NNN por plan, start, implementacion, review y correcciones repitiendo `tc2 auto` y para en las puertas del carril. Se invoca como /auto TASK-NNN.
---

# Modo automatico: `tc2 auto` en bucle

Esta skill es un atajo: solo repite `tc2 auto --json TASK-NNN` y hace lo que
dice la linea. No decide ninguna fase ni ninguna parada; las decide el CLI
(`carril::accion`, F1-10). Las ordenes sueltas (`tc2 plan`, `tc2 start`,
`tc2 review`) siguen siendo el camino de siempre.

## Bucle

1. Lanza `tc2 auto --json TASK-NNN` y lee solo esa linea JSON: no copies
   diffs ni informes a la conversacion (los detalles estan en los ficheros
   de la tarea).
2. Segun `claves`:
   - `accion=continuar` y `delegar=diseno`: lanza el agente `agente` con el
     modelo `modelo` sobre las peticiones de `peticion` (en la rama de
     estado) y publica su respuesta con
     `tc2 plan guardar TASK-NNN plan-final.md <fichero fuera del repo>`.
   - `accion=continuar` y `delegar=implementacion` o `delegar=correccion`:
     implementa (o corrige lo de `informe`) en `worktree`, con el modelo
     `modelo`, y haz commit de tus ficheros con `tc2 guardar`. Nunca
     `git add -A`: un worktree con cambios sin guardar para el bucle.
   - `accion=continuar` y `motivo=revision-ia-pendiente`: espera unos
     minutos (el check corre en CI) y repite.
   - `accion=continuar` sin `delegar`: repite.
   - `accion=detener` o `accion=preguntar`: para y dile a la persona
     `fase`, `motivo` y, si hay, `pr`. `motivo=merge-pr` es «PR listo»: el
     merge lo hace la persona (`finish`).
3. Nunca lances `approve`, `finish`, `gh pr merge` ni nada que integre: son
   puertas de la persona en cualquier modo.
