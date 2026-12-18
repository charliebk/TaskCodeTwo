# Brainstorm — TASK-216, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a19a4024d89a82bd9

## Riesgos, de mayor a menor dano
- Un falso perdidos=0 si se cambia el destino entero de `m` al commit de la recuperacion o a la punta — una implementacion que haga `m = recuperacion` en `informe::evaluar` (informe.rs:284-313) — `campos`, `cuerpo`, `config` y `ficheros` se compararian con un arbol posterior a la migracion, y un valor que la migracion perdio y alguien volvio a escribir a mano se contaria como no perdido — la recuperacion solo debe aportar entradas `legado.<k>` de `TASK-NNN#k`; cuerpo, config y ficheros siguen contra `m`.
- Se cuenta la recuperacion de otra base — `--fixed-strings --grep=recuperar-legado|<base>` encaja en cualquier parte del mensaje y como prefijo (base abreviatura de otra, o la cadena en el cuerpo de otro commit) — se aceptan claves de una recuperacion ajena — leer solo la ultima linea `Operacion:` (`pendientes::anotacion_de`), partirla por `|` y exigir nombre exactamente `recuperar-legado` y base igual al sha completo de `<base>`, como hace `historia::lleva_trailer` con `Migrado-desde`.
- Se acepta una recuperacion que no desciende de la migracion `m` — rama de estado con dos linajes (migracion rehecha, o recuperacion alcanzable desde la ref remota mientras la local es otra) — sus claves se suman a una migracion que no es la suya — exigir `--ancestry-path m..<ref>` y buscar en la misma ref (local u `origin`) donde se encontro `m`, sin mezclar.
- Contar claves que no anadio la recuperacion — usar el `legado:` entero del commit de recuperacion — tambien cuenta claves metidas a mano entre la migracion y la recuperacion (`anadir_legado` no las toca), y el criterio habla de las «anadidas por la recuperacion» — limitarse al diff padre→commit de recuperacion en cada `tarea.md`, y comparar siempre por valor YAML; nunca dar por buena una clave solo porque el trailer la anuncia.
- La comparacion se relaja para que salga 0 — `de_v1` guarda pares `(String, String)` (legado.rs:390) y `campos` compara `Value`; si al escribirse el valor cambia de forma, el test falla y la tentacion es comparar como texto — vuelve a contar como «no perdido» el caso `"10"`→`10`, que TASK-212c declaro perdida — si el test da perdida en falso, se corrige la escritura o se escala; la regla de `campos` no se toca.
- Proyectos migrados por la via de la rama de formato 2 (sin trailer `Migrado-desde`) — `recuperar::es_base` los acepta (recuperar.rs:270-292), pero `informe::migracion` devuelve `sin-migracion` — se recupera y el informe sigue rechazando (no es un falso 0, pero el criterio no se cumple) — decidir si el informe sigue el mismo camino que `es_base` o se documenta como fuera de alcance.
- Tareas `ausente` y varias recuperaciones — sin commit de recuperacion, dos (la segunda tras un `ausente` resuelto) o una tarea borrada despues — perdidos mal contados — unir las aportaciones de todas las recuperaciones validas de esa base, por tarea y clave; una tarea ausente sigue contando como perdida.

## Puntos sin retorno
- ninguno: el informe solo lee (sin cerrojo, sin fetch y sin push, informe.rs:3-4). El dano real es la decision que alguien tome fiandose de un perdidos=0 en falso (borrar la 0.16 o el legado).

## Descartado a proposito
- Commits de recuperacion hechos a mano o falsificados — si los valores se comparan, una clave con el valor correcto no esta perdida; no hace falta comprobar el hash del plan.
- Concurrencia (dos informes, o un informe durante `--plan`) — solo lectura; como mucho un rechazo conservador.
- Ref local desfasada respecto a `origin` (sin fetch) — produce una perdida en falso, no un 0 en falso; basta documentarlo.

## Desacuerdos previstos
- Con arquitectura — si propone cambiar el commit de destino del informe (migracion por recuperacion o por la punta) — en contra: la recuperacion entra como fuente adicional acotada a `legado:`, no como nuevo destino.
- Con dominio — si una clave puesta a mano en `legado:` antes de la recuperacion cuenta como recuperada — no, salvo que dominio lo decida de forma explicita; el criterio dice «anadidas por la recuperacion».

## Suposiciones no verificadas
- Que el commit de recuperacion lleva el asunto `estado: recuperar-legado` y la anotacion como ultima linea `Operacion:` — mirar `estado/transaccion.rs` y `git/estado.rs:999-1016`.
- Que `super::origen` da `base` como sha completo, igual en `informe` y en `recuperar`.
- Que `TareaV1.entradas` guarda el texto YAML crudo, de modo que `legado.<k>` vuelve a dar el mismo `Value` que el origen — confirmarlo con un `tarea.md` 0.16 con numeros, listas y comillas.
- Que no puede haber dos migraciones de la misma base en la rama de estado — `migracion` se queda con la primera con el trailer.
- Que un `--plan` sin red no deja commits de recuperacion pendientes (`exige_red` = true, recuperar.rs:249) en `refs/taskcodetwo/pendientes`.

Ficheros leidos: `migrar/informe.rs`, `migrar/recuperar.rs`, `migrar/legado.rs` (`de_v1`), `estado/pendientes.rs` (`anotacion_de`), `estado/transaccion.rs`.
