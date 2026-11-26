# Peticion al unificador — TASK-153 (ronda 1)

- Tarea: TASK-153 — Regla 4D: SHA y primera linea de stderr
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
una validación única de SHA de commit (40 y 64), un único sha256 hex (distribucion) y denegada usa git::puerto::primera_linea. (docs/auditoria-4d-2026-11-25.md, ola 3)
````

### Criterios de aceptacion

````
4D-06 (Duplicacion IMPORTANTE, crates/tc2/src/hallazgos/orden.rs:609) corregido y comprobado contra el informe: Divergente. El SHA de commit se valida de cuatro formas: orden.rs:609-611 (40 o 64 en minúsculas), crates/tc2/src/hallazgos/ronda.rs:209-210 (40 con mayúsculas), verificacion/informe.rs:91-92 (40 en minúsculas) y plataforma/conexion.rs:271 (40 en cualquier...
4D-07 (Duplicacion IMPORTANTE, crates/tc2/src/confianza/cierre.rs:219) corregido y comprobado contra el informe: sha_hex (ring) es un segundo sha256 en hex junto a distribucion::sha256::hex (crates/distribucion/src/sha256.rs:15), que ya usan seleccion/catalogo.rs:108 e inventario.rs:226; verificacion/ejecutar.rs:156 usa el de cierre
4D-08 (Duplicacion IMPORTANTE, crates/tc2/src/estado/transaccion.rs:511) corregido y comprobado contra el informe: Divergente. denegada recalcula la primera línea no vacía del stderr, que ya es git::puerto::primera_linea (crates/tc2/src/git/puerto.rs:157-164). Con stderr vacío una da el literal sin traducir y la otra txt::SIN_MENSAJE traducido
````
