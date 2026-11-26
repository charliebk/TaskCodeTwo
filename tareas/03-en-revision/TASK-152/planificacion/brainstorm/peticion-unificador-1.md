# Peticion al unificador — TASK-152 (ronda 1)

- Tarea: TASK-152 — Regla 4D: Saneado de texto y escape de ordenes
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-11-26
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

(ninguna: esta tarea no lanza brainstorm, ver el bloque de complejidad)

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles coinciden. Se lanzan ningun rol.

## Como consolidas

No hay salidas de brainstorm que consolidar: redacta el plan directamente a partir del enunciado. Deja dicho en el plan que se redacto sin brainstorm y por que (el numero de roles sale del lookup de complejidad, no de un descuido).

## Que tiene que traer el plan final

- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Riesgos aceptados y que los contiene.
- Plan de pruebas.
- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Enunciado de la tarea

### Objetivo

````
tablero::sanear y plataforma/errores pasan por dato::es_de_formato; una sola función de comillas por Sistema para init y desinstalar, con sus tests juntos. (docs/auditoria-4d-2026-11-25.md, ola 2)
````

### Criterios de aceptacion

````
4D-04 (Duplicacion IMPORTANTE, crates/tc2/src/tablero.rs:282) corregido y comprobado contra el informe: Divergente. tablero::sanear tiene su propia lista de caracteres Unicode de formato y le faltan los que sí quita dato::es_de_formato (crates/tc2/src/dato.rs:120-145): 600-605, 6DD, 70F, 206A-206F, FFF9-FFFB y las etiquetas E0001 y E0020-E007F. board,...
4D-05 (Duplicacion IMPORTANTE, crates/tc2/src/init/inventario.rs:52) corregido y comprobado contra el informe: comillas(s, windows) repite el escape de órdenes para el shell de la persona de orden_borrar (crates/tc2/src/desinstalar/mod.rs:371-380). Ya difieren en cómo eligen el sistema (cfg!(windows) frente a Sistema) y sus tests están separados. Es lógica contra...
````
