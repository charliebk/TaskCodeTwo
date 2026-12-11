# Peticion al unificador — TASK-064b (ronda 1)

- Tarea: TASK-064b — historia, transaccion y vuelta atras (parte b de TASK-064)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-11
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

- `salida-brainstorm-arquitectura-1.md` — rol arquitectura
- `salida-brainstorm-riesgos-1.md` — rol riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (4 puntos): **media**
- Senales encontradas:
  - palabra_alto_riesgo: migracion (+2)
  - dependencias: 1 dependencias (TASK-064a) (+1)
  - criterios_aceptacion: 6 criterios (umbral: 5) (+1)

Los dos niveles coinciden. Se lanzan 2 roles.

## Como consolidas

1. Lee las salidas de arriba. **Si alguna falta o esta sin rellenar, sigue adelante con las que haya y escribe en el plan cual falto**: un plan con un punto de vista menos, dicho, vale mas que un plan que finge estar completo.
2. **No promedies.** Donde dos roles discrepen, el plan dice quien propone que, cual gana y por que. Un desacuerdo resuelto con una frase intermedia que no defiende nadie es la peor salida posible de este paso.
3. **Si no discrepan en nada, eso es la alarma, no la nota de calidad**: significa que los roles recibieron el mismo contexto o que alguno no hizo su trabajo. Dilo en el plan.
4. Cada afirmacion del plan que venga de un rol se atribuye a ese rol.

## Que tiene que traer el plan final

Una seccion `## <nombre>` por viñeta, con el nombre literal que abre la viñeta y en este orden (approve busca la linea de la duracion y la seccion de reutilizacion):

- Enfoque propuesto: empieza por la linea `Duracion estimada: N min` (de la rama abierta al cierre con merge, con sus senales) y sigue con lo concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Desacuerdos entre roles, y como se resuelven: quien propone que, cual gana y por que.
- Riesgos aceptados y que los contiene: cada riesgo, el rol que lo trajo y que lo contiene.
- Plan de pruebas: tests nuevos por criterio, de 1 a 3 por criterio (si se pasa, el motivo), cada uno con la mutacion que lo pondria rojo.
- Lo que necesita decision de una persona: lo que hay que decidir antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Enunciado de la tarea

### Objetivo

````
Parte b del troceo de TASK-064 (F9-2 taskctl actualizar), partes TASK-064a, TASK-064b, TASK-064c en la rama feature/task-064-f9-2-taskctl-actualizar.

`migrar/historia.rs` y `migrar/aplicar.rs`, con el puerto git ampliado en estrecho (decision de Carlos). Se añaden `Subtree` (solo `split -P tareas`), `Switch` y el borrado de `actualizar/formato-2` y de la rama de estado con su SHA, cada uno con su forma comprobada antes de lanzar git. Todavia sin push ni `--deshacer`.
````

### Criterios de aceptacion

````
Sin escribir nada: un `--plan` distinto del recalculado sale con 3; un hueco bloqueante, con 5; una precondicion (tarea a medias, arbol sucio o ID repetido), con 4.
Escribe, en orden: - el marcador; - el split (`taskcodetwo/tareas`, huerfana); - el aplanado (solo renombres, con `Migrado-desde: <sha>`); - el commit de formato 2; - la rama `actualizar/formato-2`. Despues monta `tareas/` con `estado::montaje::montar`.
Un fallo en cualquier paso lanza la vuelta atras: quita el worktree, vuelve a la rama y el SHA previos, y borra las dos ramas y `.git/taskcodetwo/actualizar/`. Quedan 0 refs nuevas, `git status` limpio y el mismo plan recalculado.
Una migracion a medias (marcador mas rama de estado cuyo arbol es el de `tareas/` en la base) se reanuda sin duplicarse.
Desde un worktree enlazado sale `rechazada motivo=worktree-enlazado` (MEN-4 de F9-1).
La config plana de la 0.16 se lee como la 0.16 en las lineas, no solo en los valores (notas N-1 a N-4 de la ronda 4 de TASK-064a): las lineas sangradas son claves, el BOM se quita, una linea sin `:` o con la clave vacia y una clave repetida dan error. Ademas, los casos `+5`, `["a\"b", c]` y dos espacios antes de `#` en el test de `plana_016`.
````
