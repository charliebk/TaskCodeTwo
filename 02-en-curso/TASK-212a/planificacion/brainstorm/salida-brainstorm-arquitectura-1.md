# Brainstorm — TASK-212, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: aaae6bcde5e9136a7

## Enfoque
Un catálogo único y sin E/S de la adenda (`migrar/legado.rs`) que dice el destino de cada `fm:`, `cfg:` y fichero. Lo consultan cuatro partes: el plan (`Destino::Retirar` pasa a `Legado`), la historia (los ficheros `legado/` van en el commit de formato 2), el criterio (una capa nueva compara campo a campo) y una `Operacion` de recuperación sobre `estado::transaccion`. `Tarea` pasa a tener `legado` con tipo propio y deja de tratarlo como clave desconocida.

## Piezas y limites
- `migrar/legado.rs`: se crea nuevo. Hoy la tabla está repartida en `RETIRADAS` (`migrar.rs:64`), `RENOMBRADAS` y `destino()` (`formato2.rs:18-44`) y los `CLAVES_016` sueltos. Se unifica en una sola tabla (patrón de origen, ruta o clave de destino y tipo), y la regla por defecto pasa a ser `legado motivo=no-inventariado`. La reutilizan el plan, la historia, el criterio, la recuperación y la TASK-093 (desinstalar). Sin esto habría cinco copias de la tabla.
- `tarea/modelo.rs` (`Tarea`, `TareaV1`, `desde_v1:685`, `escribir:936`): se extiende. Se añade un campo `legado: Vec<(String,String)>` con el texto crudo de cada clave, aparte de `desconocidas`. `desde_v1` mete ahí `revision_codex`, `ultimo_commit_revisado` y las claves desconocidas, y lo emite como bloque `legado:`. El lector de formato 2 lo reconoce como clave conocida, así que doctor deja de avisar. `TareaV1` tiene que guardar el texto crudo de esas dos claves, no solo `bool` y `Option`.
- `migrar/formato2.rs` y `migrar.rs::config:403`: se extienden. `Destino::Retirar` pasa a `Destino::Legado`, la acción `retirar` pasa a `legado`, y la clave desconocida, que hoy queda en `Conservar` y rompe `config::leer`, pasa a `Legado`. El plan lleva además una acción por fichero de legado, con su hash (las filas 34-36, 69-70 y 72-76).
- `migrar/historia.rs::construir:220`: se extiende. Los ficheros `legado/**` entran en el tercer commit (formato 2) y no en uno nuevo, porque `raiz():284` reconstruye la historia dando por hecho que la punta es el aplanado o su hijo. Los ficheros que vienen de la base entran como `Entrada` con el mismo blob y la ruta cambiada (byte a byte, sin convertir a `String`): `construir_commit_de_entradas` en vez de `construir_commit`. Los de `.git/taskcode/` entran como `Cambio` leídos del disco.
- `migrar/criterio.rs`: se extiende. Se añade una capa `campos` (recuento y hash por tarea y campo, del origen frente al destino traducido o en legado, según el catálogo) y una capa `ficheros` (hashes de `legado/`). Sale de las dos lecturas por lotes que `evaluar` ya hace (`tareas_016` y `tareas(vista_estado)`). `--informe` NO llama a `seguidos` por tarea: con Topoplanet serían más de 2400 procesos de `git log --follow`. La historia y el `--follow` se quedan en `--plan`.
- La recuperación del proyecto ya migrado: se crea una `Operacion` nueva (`RecuperarLegado`) que pasa por `estado::transaccion`. El precedente es `toma/operacion.rs`, que ya conserva las claves desconocidas, y su `aplicar()` devuelve `Vec<Cambio>`. Así se hace un solo commit en `taskcodetwo/tareas` sin `--force`, con fetch y reintentos. No se reutiliza `historia::construir`, porque `sin_ramas_previas` lo rechaza y el ADR prohíbe volver a ejecutar la migración.

## Orden de construccion
1. `legado.rs` (el catálogo), `Destino::Legado` y el campo `Tarea.legado`, con lectura y escritura. Se puede entregar solo: `desde_v1` ya no pierde nada.
2. Las acciones de legado en el plan y los ficheros `legado/` en el commit de formato 2 de `historia::construir`. Cambian la salida y el hash del plan.
3. Las capas `campos` y `ficheros` en `Criterio`, y `Modo::Informe { desde: Option<sha> }` en `leer_opciones:684`, en solo lectura.
4. `RecuperarLegado` con `--desde <sha>` sobre un proyecto `ya_migrado`: planifica lo que falta y escribe por `transaccion`.
5. Los textos de los avisos `config/validar.rs:188` y `config/mod.rs:468` («retirada» pasa a «en legado»), y la salida `claves-retiradas` pasa a `claves-legado`.

## Alternativa descartada
- Un quinto commit «legado» encima del de formato 2: rompe `historia::raiz` y con ello la reanudación de la TASK-187e (la punta deja de ser el aplanado o su hijo). Además, el criterio miraría un commit que el plan no describe.
- Un fichero aparte por tarea (`TASK-NNN/legado.yml`) en vez de un bloque en el frontmatter: contradice la adenda de F1-12 («bajo un mapa `legado:` de la tarea») y obligaría a dos lecturas por tarea en el criterio.

## Desacuerdos previstos
- Con dominio y testing, sobre si `--informe` escribe. Mi posición: `--informe` solo lee, y la recuperación escribe únicamente con `--desde <sha> --plan <hash>`, igual que `--simular`/`--plan` en el resto de la orden. El criterio 3 dice «`--informe` recupera», y eso lo resuelve el unificador.
- Con riesgos, sobre el hash del plan. Las acciones nuevas de legado cambian el hash, así que una migración a medias con un marcador antiguo saldría `plan-distinto`. Mi posición: se acepta sin compatibilidad, porque no hay migraciones a medias de la 0.16 vivas fuera de las pruebas.
- Con dominio, sobre legado crudo o normalizado. Mi posición: crudo, línea a línea desde `Partes` (byte a byte, como dice la adenda), no reserializado desde `TareaV1`.

## Suposiciones no verificadas
- Que el texto crudo de `Partes.entradas` (`tarea/yaml.rs:98-140`) traiga la línea entera de la clave y se pueda sangrar bajo `legado:` sin cambiar el valor. No lo he leído: hay que mirar `yaml.rs` y `desconocidas()` en `modelo.rs:626`.
- Que los ficheros de `.git/taskcode/` sean UTF-8, porque `Cambio.contenido` es `String` (`git/estado.rs:25`). Si alguno no lo fuera, haría falta en `git/estado.rs` una función que haga `hash-object -w` por ruta y devuelva una `Entrada`. Hay que mirar los 37 ficheros de TaskCodeTwo y los 12 de Topoplanet.
- Que `estado::transaccion` aguante 1200 `Cambio` en un solo commit sin una política que lo trocee. Hay que mirar `estado/transaccion.rs:238` y `Contexto::nuevo`.
- Dónde avisa hoy doctor de las claves desconocidas: no lo he encontrado con `grep` en `doctor`/`config`. Hay que localizarlo para quitar `legado` del aviso.
- Que la TASK-093 vaya a consumir `migrar/legado.rs`, lo que obliga a que sea `pub(crate)` y no privado de `migrar`. Hay que confirmarlo con el plan de la TASK-093.
