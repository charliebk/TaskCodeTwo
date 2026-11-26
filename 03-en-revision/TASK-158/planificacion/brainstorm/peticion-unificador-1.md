# Peticion al unificador — TASK-158 (ronda 1)

- Tarea: TASK-158 — Regla 4D: Soporte de tests unitarios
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
un solo Doble de plataforma, carpeta temporal y AHORA/ana en git::prueba o estado::prueba. (docs/auditoria-4d-2026-11-25.md, ola 8)
````

### Criterios de aceptacion

````
4D-29 (Duplicacion IMPORTANTE, crates/tc2/src/plataforma/prueba.rs:18) corregido y comprobado contra el informe: Parcial, inesperada y Doble (unas 70 líneas) son copia casi literal de crates/tc2/tests/comun/plataforma.rs:15-89, introducida por TASK-148f. Ya hay precedente de compartir con #[path] (github.rs:1006) o con una feature de pruebas
4D-30 (Duplicacion IMPORTANTE, crates/tc2/src/estado/montaje.rs:326) corregido y comprobado contra el informe: El helper de carpeta temporal de tests unitarios (temp_dir/tc2-tests/x-nombre-pid y borrarla) está copiado en unos 19 ficheros de src (estado/frescura.rs:330, estado/cerrojo.rs:69, git/prueba.rs:54 y :69, git/estado.rs:505, lectura.rs:137...), y struct...
4D-31 (Duplicacion IMPORTANTE, crates/tc2/src/ciclo/prueba.rs:11) corregido y comprobado contra el informe: AHORA y ana() de test siguen copiados en plan/operacion.rs:522-531, crates/tc2/src/revision/operacion.rs:197-206, toma/operacion.rs:275 y :281-287 y plan/guardar.rs:155-161; estado/dueno.rs:107 importa ciclo::prueba. Corrección de A7-04 y A8-18 a medias
````
