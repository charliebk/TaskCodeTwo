# Peticion de brainstorm — TASK-064b, rol arquitectura (ronda 1)

- Tarea: TASK-064b — historia, transaccion y vuelta atras (parte b de TASK-064)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-11
- Rol: `brainstorm-arquitectura` — lanzalo con el agente de ese mismo nombre
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md`

## Tu pregunta

> Dado lo que ya existe, ¿donde encaja este cambio y que forma tiene?

## Que miras

- Los modulos y ficheros que ya resuelven algo parecido, para extenderlos en vez de duplicarlos.
- Que se crea nuevo, que se extiende y en que orden se construye.
- Los limites que el cambio cruza: contratos publicos, formatos de fichero, esquemas.
- El precedente interno mas cercano: como se resolvio la ultima vez un problema de esta forma.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Como se prueba (es del rol de testing).
- Por donde se rompe (es del rol de riesgos).
- Las reglas de negocio (son del rol de dominio).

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

## Como entregas

Escribe en `salida-brainstorm-arquitectura-1.md`, con estas secciones y en este orden:

- Enfoque
- Piezas y limites
- Orden de construccion
- Alternativa descartada
- Desacuerdos previstos
- Suposiciones no verificadas

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
