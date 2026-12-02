# Plan — TASK-170: F7-5 Regla 4D preventiva en todo el ciclo del plugin

(Consolidado por el unificador a partir de 2 roles lanzados en paralelo, arquitectura y riesgos; la heuristica da complejidad media, 4 puntos. Los desacuerdos se senalan, no se promedian. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto

Duracion estimada: 60 min (parte a del troceo; la tarea entera estimaba 225 min)
Senales: unos 12 ficheros de codigo previstos (plan, revision, hallazgos, git/diff, regla4d nuevo, skill auto), 3 capas (plantilla y puertas, detector puro, prompt y skill), 8 criterios de los que se proponen 6. Version completa con los 8 criterios: unos 480 min (los 5 pasos de arquitectura mas el cierre).
Version minima, ordenada por lo que mas previene con menos ruido: (1) `approve` exige `## Reutilizacion (Regla 4D)` con contenido; (2) `review` exige la autorrevision 4D en el formato que ya escribe taskctl, y se endurecen las fichas y la severidad; (3) modulo puro `crates/tc2/src/regla4d/` con los candidatos de duplicacion, en local; (4) desviacion y diluvio como avisos en `review`.
Se proponen como tarea aparte: el criterio 8 (medicion entre auditorias) y los candidatos dentro del prompt de CI (parte del criterio 6). No se crea ninguna orden de ciclo nueva (arquitectura). Lo de TASK-055a/b/c se reutiliza y no se repite (arquitectura: auto/mod.rs:421, mod.rs:1142 y :1965, ciclo/operacion.rs:278).

## Reutilizacion (Regla 4D)

- `regla_4d_completa` (hallazgos/mod.rs:2031; usos: ciclo/operacion.rs:282, tests en mod.rs:2434-2440 y tests/inyeccion.rs:194) — es el modelo de la comprobacion pura hermana para el plan; riesgos avisa: copiarla tal cual solo comprueba que haya algo y eso es disfraz.
- `aprobable` y `es_esqueleto` (plan/aprobar.rs:206 y :104-115), `Cuerpo::seccion` (tarea/cuerpo.rs:182), `Revisar::aplicar` (revision/operacion.rs:123), `hallazgos::Diff` (hallazgos/mod.rs:499), `Regla4d` (mod.rs:229), `validar_uno` y `MOTIVOS` (mod.rs:805 y :95) — sitios donde se cuelgan las puertas (arquitectura).
- `seleccion::globs` y `normalizar` (seleccion/mod.rs:132 y :147) — para el alcance. Hueco 4D que no vio arquitectura: ya hay tres comparadores de globs (seleccion/mod.rs:132, carril.rs:385 y confianza/cierre.rs:20). Este plan usa el de seleccion, no crea un cuarto y deja fuera unificar los tres (se anota como hallazgo para otra tarea).
- Nuevo: `regla4d/` (duplicacion, alcance, tamano), porque el unico generador de candidatos esta en taskctl, fuera del repo, y solo mira nombres (arquitectura). Nuevo tambien el parser de numstat, pero sacado de `diff_paso` (git/diff.rs:61-79, su unico uso) para no tener dos.

## Desacuerdos entre roles, y como se resuelven

- Que bloquea la desviacion y el diluvio — arquitectura: bloquean en `review` si no se anotan o justifican / riesgos: solo avisan, porque los planes no traen rutas limpias (TASK-055c), el `## Resultado` se rellena al cerrar (tarea/cuerpo.rs:21), 122 de ~159 tareas tienen `complejidad: null` y el carril sale del propio diff (carril.rs:72) — recomendado: riesgos — trae evidencia medida, y la propia arquitectura deja como suposicion que el Resultado se pueda comprobar en `review`. Decide la persona (contradice el texto de los criterios 3 y 4).
- Formato de la autorrevision — arquitectura: una linea nueva por ronda, «mutante en verde y control en rojo» / riesgos: el formato que ya escribe taskctl, `- 4D — <sha>: ... N tests mutados, los N en rojo`, por sha, con N=0 valido y exigido solo a tareas aprobadas con la version nueva — gana riesgos — leerlo literal rechazaria todas las autorrevisiones ya escritas, y cambiar el formato rompe RF-22 y F1-9.
- Titulo de la seccion del plan — arquitectura: `## Reutilizacion 4D` / riesgos: `## Reutilizacion (Regla 4D)`, que ya esta en 68 planes — gana riesgos — es el titulo que ya existe, y otro distinto seria una Desviacion.
- Donde se guarda el recuento 4D — arquitectura: en `roles.revision.avisos` por medio de `AnotacionRevision`, sin cambiar el esquema / riesgos: nada dentro de `roles` (por `deny_unknown_fields`, modelo.rs:328-362): clave de nivel superior o fichero aparte, y avisa de que lo que se sube a la rama de estado no tiene vuelta atras — sin decidir: va a la persona. Si el criterio 8 sale a otra tarea, esta decision sale con el.
- `## Alcance` en la plantilla — arquitectura: seccion nueva, sin ella no hay con que medir / riesgos: cambiar la plantilla rompe `es_esqueleto`, que compara byte a byte; un plan sin rutas legibles da «plan sin rutas» y no se rechaza — gana riesgos en la forma: el plan se puede aprobar sin `## Alcance`, y si no la trae se avisa en vez de rechazar.
- Generador de candidatos — arquitectura: hash de bloques normalizados por lineas / riesgos: portarlo sin filtro trae los falsos positivos de taskctl (TASK-039, `actions/checkout@` 18 veces, install.sh frente a install.ps1) — se queda el detector de arquitectura con las condiciones de riesgos: descartar cuerpos triviales, excluir `tareas/` y un tope de «y N mas». Sin esas condiciones, riesgos dice que mejor no entregarlo.
- Candidatos en CI — arquitectura: `tc2 hallazgos candidatos` sobre `base/` dentro del workflow / riesgos: el workflow no saca el head (revision-ia.yml:165-169), recorta el diff (:437) y los nombres del PR no son de fiar — recomendado: tarea aparte, porque riesgos muestra que contra la base sola no se ve una copia entre dos ficheros nuevos.

## Riesgos aceptados y que los contiene

- Comprobar la autorrevision solo por presencia es un disfraz — riesgos — se exige que el sha sea un commit de la rama y se lee N; si no, rechazo con motivo propio.
- Anotar la linea cambia el sha que cita — riesgos — vale el sha del ultimo commit de codigo.
- Las tareas en curso o de otros proyectos quedan bloqueadas — riesgos — solo se exige si la fila `approve` de `## Transiciones` es de la version nueva o posterior; adenda a F1-9.
- Plantilla nueva frente a esqueletos ya publicados — riesgos (no se puede deshacer) — `es_esqueleto` tiene que reconocer el esqueleto viejo y el nuevo; con test.
- Candidatos tan ruidosos que nadie los lee — riesgos — nunca bloquean (los dos roles estan de acuerdo), con filtro de triviales y un tope.
- Sin cubrir: «revisoras locales» del criterio 6 — arquitectura: tc2 no tiene revisoras locales (revision/mod.rs:1-28) — se cubren con el texto de la skill auto y de `instrucciones()`.
- Sin cubrir: Disfraz en comentarios que prometen y en stubs — riesgos lo descarta como deteccion automatica — solo va en la ficha y en la instruccion a las revisoras (arquitectura, mod.rs:286).
- Suposicion no verificada: que haya alguien que escriba `## Autorrevision` en tc2 (no hay orden en lib.rs) — riesgos — mirar quien la escribe antes de la parte 2.
- Suposicion no verificada: que Topoplanet u otros proyectos usen ya `tc2 approve` y `tc2 review` — riesgos — si no los usan, el riesgo de bloquear a otros baja.
- Suposicion no verificada: que la tabla de umbrales de diluvio la decida alguien — arquitectura, porque no existe ninguna — la decide la persona; tambien si se puede sobreescribir por config.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- `approve` con la seccion vacia o sin ella da `motivo=plan-sin-reutilizacion-4d` y no escribe nada — `aprobable` sobre un plan de fixture — sin la comprobacion, test en rojo — arquitectura y criterio 1.
- `es_esqueleto` reconoce el esqueleto viejo y el nuevo — plantilla anterior guardada como fixture — si se compara solo con la nueva, rojo — riesgos.
- `review` sin linea 4D, o con un sha que no es de la rama, rechaza; con N=0 pasa — `Revisar::aplicar` sobre un `tarea.md` de fixture — si se acepta cualquier linea, rojo — riesgos y criterio 5.
- Duplicacion declarada MENOR se rechaza con su motivo — `validar_uno` — si se quita la severidad minima, rojo — arquitectura y criterio 6.
- Una copia real en `.rs` y otra en `.sh` salen como candidatos con fichero:linea del original, y un `match` de literales no sale — `regla4d::duplicacion` con un diff de prueba — sin el filtro de triviales, rojo — arquitectura, riesgos y criterios 2 y 7.
- Ruta fuera de `## Alcance` y diff por encima del umbral avisan; un plan sin `## Alcance` da «plan sin rutas» — `regla4d::alcance` y `tamano` — si se compara por sufijo laxo, rojo — riesgos y criterios 3 y 4.

## Lo que necesita decision de una persona

- Que bloquea y que solo avisa. Recomendado (riesgos): bloquear solo en `approve` (seccion de reutilizacion con contenido) y en `review` (autorrevision en el formato de taskctl); candidatos, desviacion y diluvio solo como aviso. Esto cambia el texto de los criterios 3 y 4, y no lo decide un rol.
- Donde se guarda el recuento 4D: en `roles.revision.avisos` (arquitectura) o en una clave de nivel superior o un fichero aparte (riesgos). Recomendado: decidirlo cuando se haga el criterio 8, porque lo que se sube a la rama de estado no tiene vuelta atras.
- Recortar el criterio 8 y los candidatos en CI a tareas aparte. Recomendado: si. Riesgos muestra que con 108 frente a 114 no hay tendencia, que los formatos de tabla son distintos y que el parser puede dar 0 sin avisar; arquitectura lo hace depender de TASK-058b. Para CI hace falta comparar la base mas el diff, con su propia cerca F6-7.
- Recortar el diluvio (parte 4) si un aviso sin datos de complejidad se considera ruido. Los umbrales por carril los tiene que fijar una persona.

Respuestas (Carlos, 2026-12-02): partes 1 a 3; desviacion y diluvio solo como aviso y fuera de esta tarea (parte 4 a tarea aparte), igual que el criterio 8 (medicion entre auditorias) y los candidatos en el prompt de CI. El recuento 4D se decide con el criterio 8. Los criterios 3, 4 y 8 del enunciado y la mitad CI del 6 quedan para tareas nuevas, anotado en el Resultado.

## Troceo

### Parte a: reutilizacion obligatoria en approve
Duracion estimada: 60 min

Entrega: la plantilla `plan_final` y `que_trae` (plan/plantillas.rs:363 y :289) llevan `## Reutilizacion (Regla 4D)`; `aprobable` rechaza un plan sin ella o con ella vacia; `es_esqueleto` reconoce las dos plantillas; las instrucciones de la skill obligan a buscar el helper antes de crear uno y prohiben copiar con pequenas diferencias.
- [ ] `approve` de un plan sin la seccion, o con ella vacia, da `plan-sin-reutilizacion-4d` y no escribe nada
- [ ] quitar la comprobacion pone el test en rojo
- [ ] el esqueleto viejo y el nuevo se reconocen como esqueleto
- [ ] el texto de la skill pide buscar todos los usos antes de crear, y su test de `include_str!` sigue en verde
- [ ] `cargo xtask verificar --perfil rapida` en verde

### Parte b: autorrevision 4D exigida en review y Disfraz mas estricto
Duracion estimada: 75 min

Entrega: `Revisar::aplicar` lee `- 4D — <sha>: ... N tests mutados` (sha de la rama, N leido, N=0 valido), solo para tareas aprobadas con la version nueva; la ficha Disfraz suma tests que no comprueban, comentarios que prometen y stubs; `validar_uno` rechaza duplicacion o disfraz por debajo de IMPORTANTE.
- [ ] `review` sin la linea, o con un sha que no es de la rama, rechaza con su motivo
- [ ] una tarea aprobada con una version anterior no se bloquea
- [ ] una duplicacion declarada MENOR se rechaza con un motivo nuevo en `MOTIVOS`
- [ ] adenda a la ADR F1-9 escrita
- [ ] `cargo xtask verificar --perfil rapida` en verde

### Parte c: candidatos de duplicacion deterministas en local
Duracion estimada: 90 min

Entrega: `regla4d::duplicacion`, puro e independiente del lenguaje, sobre el diff mas el corpus leido con `ls-tree` y `cat-file --batch`; filtro de triviales, excluye `tareas/`, tope con «y N mas»; `tc2 hallazgos candidatos` los saca como Candidatos 4D.
- [ ] un diff con una copia real en `.rs` y otra en `.sh` da los dos candidatos con fichero:linea del original
- [ ] un `match` de literales y `uses: actions/checkout@` no salen como candidatos
- [ ] los candidatos nunca hacen fallar ninguna orden
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-02: TASK-170a, TASK-170b, TASK-170c, todas en la misma rama. Este plan es el de TASK-170a; las demas partes se planifican al empezarlas.
