# Plan — TASK-093: F9-10 Desinstalacion limpia de TaskCode 0.16

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 300 min (de la rama abierta al cierre con merge; senales: unos 7 ficheros de codigo —`migrar.rs`, `migrar/informe.rs`, `desinstalar/mod.rs`, `desinstalar/v016.rs` nuevo, `desinstalar/maquina.rs`, `desinstalar/texto.rs`, catalogo i18n `desinstalar.rs`—, 2 capas migrar → desinstalar, un modulo de tests de integracion compartido que se mueve, 4 criterios y documentacion: `docs/distribucion/instalar.md:200` y el «No verificado» del ADR F1-12, linea 1238). Pasa de 60 min: lleva `## Troceo`.

**Donde encaja.** No se crea una orden nueva. Se extiende `tc2 desinstalar` (F2-14, `crates/tc2/src/desinstalar/`), que ya tiene: ambitos `--maquina` y `--proyecto`; `--simular` con el patron «plan como dato» (`plan_dato`); una linea `accion ruta= clase= dueno= decision=` por cosa; la puerta `extra.bloquea`, que deja todo en `rechazada` sin tocar nada (`desinstalar/mod.rs:358-375`); efectos `Fichero`, `Carpeta`, `Reescribir` y `PathUsuario`. Hoy reconoce lo de la 0.16 pero lo deja en `dueno=taskcode-016 decision=conserva` con motivo `desinstalacion-f9-10` (`maquina.rs:518-562`, `proyecto.rs:272,290`). F9-10 da a esas lineas un modo en el que se borran.

**Forma.**
1. Opcion nueva `--016` en `desinstalar::Opciones`, combinable con `--proyecto` y `--maquina`; con `--proyecto` exige `--desde <sha>`. Con `--016` el plan solo contiene lo de la 0.16. `plan()` elige entre `proyecto::plan`/`maquina::plan` y `v016::plan_proyecto`/`v016::plan_maquina`.
2. Puerta del informe (C3). `v016::plan_proyecto` llama primero a `pub(crate) fn migrar::sin_perdida(g, dir, desde) -> Result<Veredicto, Informe>`, que sale de partir `informe::evaluar` en calculo (`Veredicto { migracion, perdidos, cambiados, locales: Vec<(ruta, destino)> }`) y presentacion (`informe()`); `orden` sigue devolviendo la misma linea byte a byte. Si el veredicto no esta en verde (`perdidos > 0`, `sin-migracion`, `sin-origen`), el plan anade `clase=informe dueno=taskcode-016 decision=conserva motivo=<motivo>` con `bloquea=true`: `rechazada` sin tocar nada, tambien con `--simular`. Desinstalar consume el struct, no el texto del contrato.
3. Donde quedo el dato (C4). `desinstalar::Extra` gana `dato: Option<&'static str>` (`Tipo::nombre()` de `migrar::legado`: traducido, legado, regenerado, del-proyecto) y `a: Option<String>` (`<commit de migracion>:<ruta en la rama de estado>`), impresos por `Accion::linea()` y `Accion::json()`. El destino sale de `Veredicto.locales` (`legado::al_legado`); el tipo de `legado::fila_fichero`.
4. Que borra en el proyecto. Cada fichero de `.git/taskcode/` es una accion `Efecto::Fichero`: con fila legado e igual en el legado, `dato=legado a=...`; `cadena.lock` (fila 77) `dato=regenerado`; al final la carpeta con `CarpetaSiVacia`; uno en `Veredicto.cambiados` se conserva y bloquea (decision 6); `logs/` (fila 78) y `.claude/**` (fila 79) `dueno=proyecto decision=conserva dato=del-proyecto` sin efecto; lo versionado de tipo legado que sigue en `develop` (filas 69, 70, 83-85, `.taskcode/doctor-deploy.yml`) `decision=persona` con `orden=git rm ...` (decision 5). No se toca la rama de estado, ni `develop`, ni la config de formato 2.
5. Maquina. Plugin `taskcode-plugin@<mk>`: `decision=persona orden=claude plugin uninstall ...` con `plugins()` parametrizada (sus hooks se van con el, fila 80 `dato=regenerado`). Cache del marketplace: orden para la persona. Status line que empieza por `taskctl`: `Efecto::Reescribir` con `quitar_miembro` (decision 4). Hooks de `settings.json` con `taskctl`: aviso, nunca se editan. Entrada de `taskctl` en el PATH de usuario: `Efecto::PathUsuario` (decision 9).

**Orden de construccion** (cada paso compila y deja develop en verde):
1. Partir `informe::evaluar` y exponer `migrar::sin_perdida`; los tests de `informe` no cambian.
2. `Extra.dato`/`a`, `--016`, `--desde` y la constante `DUENO_016`.
3. `v016::plan_proyecto`: puerta, `.git/taskcode/`, conservados y versionados.
4. `v016::plan_maquina`.
5. Catalogo i18n, `instalar.md` y el ADR F1-12 (cerrar el «No verificado» y la contradiccion entre el punto 6 y la fila 81).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `desinstalar::{Accion, Decision, Efecto, Extra, Hecho, desinstalar, aplicar, reescribir}`: plan como dato, puerta `bloquea`, `plan_dato::rechazar`, aplicacion en orden.
- `maquina::{instalados, plugins, quitar_miembro, claude}` y `avisos_de_hooks` (`maquina.rs:409-566`, `mod.rs:308`).
- `proyecto::cerrojo_libre`, `dir_comun`, `localizar_principal`, `orden_borrar`.
- `migrar::informe::{evaluar, migracion, recuperaciones}` (TASK-212c/216), sin repetir nada.
- `migrar::legado::{al_legado, fila_fichero, Tipo::nombre, GIT_TASKCODE}`; `migrar::leer_git_taskcode` (`informe.rs:410`); `recursos::PLUGIN_016`.
- Fixtures `repo_aplicable`, `bare`, `git_taskcode`, `informe_sin_escribir` y la tecnica de `informe_nombra_lo_perdido` (`tests/actualizar_proyecto.rs:1030-1454`), movidas a `tests/comun/` para usarlas desde `tests/desinstalar.rs`, sin copiarlas.

Duplicaciones que se unifican de paso: el literal `"taskcode-016"` (4 veces: `maquina.rs:519,560`, `proyecto.rs:272,290`) pasa a `DUENO_016`; el filtro `"taskcode-plugin"` a mano en `maquina.rs:557` pasa a `recursos::PLUGIN_016`; la deteccion de `taskctl` (`maquina.rs:518` y `adopcion.rs:361`) generaliza `texto::nombra_tc2`/`hooks_con_tc2` a `nombra(command, ejecutable)`/`hooks_que_nombran(v, ejecutable)` (`adopcion::nombra` tiene otra semantica y se deja, anotado); `plugins()` se parametriza por nombre.

Nuevo: `desinstalar/v016.rs` (no hay plan que borre lo de la 0.16; meterlo en `proyecto.rs` mezclaria dos duenos); `migrar::Veredicto` y `sin_perdida` (hoy el informe solo devuelve texto de contrato); campos `dato=` y `a=` (copia el nombre `a=` del plan de `actualizar`, adenda TASK-212b).

## Lo que el rol no cubrio

- Riesgos y modos de fallo: no revisados como rol; abajo solo los que se ven desde la forma.
- Reglas de negocio: si borrar `gitflow-*.log` de otros clones (con copia en el legado) es aceptable, y que cuenta como «rastro» en ficheros versionados (decisiones 3, 5 y 6).
- Estrategia de pruebas: sin rol de testing.
- C1 en maquina: depende de ordenes que ejecuta la persona (`claude plugin uninstall`, quitar el marketplace); el binario no puede afirmarlo solo (decision 9).
- C2: se cumple porque el plan `--016` no contiene acciones sobre la rama de estado ni `develop`.

## Riesgos aceptados y que los contiene

| Riesgo | Rol que lo trajo | Que lo contiene |
|---|---|---|
| `.git/taskcode/` cambio despues de migrar (el informe lo cuenta como `cambiado`) y borrarlo perderia lo nuevo | arquitectura | Esa linea queda en `conserva` y `bloquea` (decision 6) |
| El fichero cambia entre `--simular` y la aplicacion | arquitectura | Cerrojo (`cerrojo_libre`); comprobar el hash al borrar es la decision 10 |
| `.git/taskcode/` de otros clones no se migro (ADR F1-12, l. 1103-1107) | ADR F1-12 | La puerta usa los ficheros locales del clon: si no estan en el legado, no salen en `locales` y bloquea (confirmar al implementar) |
| Partir `informe::evaluar` cambia su salida | arquitectura | Los tests de `informe` y `actualizar_proyecto.rs` no se tocan y siguen en verde |

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1: T1 (integracion, `tests/desinstalar.rs`): repo migrado con `git_taskcode` y `logs/x.log`; `desinstalar --016 --proyecto --desde <base>` deja `.git/taskcode/` borrado, `logs/x.log` igual y `ok`. Mutacion: `cadena.lock` como conserva. T2 (integracion, HOME falso y `MaquinaEnMemoria`): con `taskcode-plugin@mk` y `statusLine.command="taskctl estado --stdin"`, `--016 --maquina` da `decision=persona orden=claude plugin uninstall taskcode-plugin@mk` y `settings.json` sin `statusLine` y con el resto igual. Mutacion: filtrar por `huella::NOMBRE` en vez de `PLUGIN_016`.
- C2: T3 (sobre T1): `develop`, `taskcodetwo/tareas` y `origin/taskcodetwo/tareas` con el mismo sha antes y despues, mismo numero de commits en `git log -- tareas`, y `actualizar --informe --desde <base>` sigue `ok perdidos=0`. Mutacion: anadir `BorrarRamaEstado` al plan `--016`.
- C3: T4 (integracion): clave quitada de un `tarea.md` en la rama de estado: `rechazada motivo=perdidos`, codigo 3, instantanea identica (incluido `.git/taskcode/`), tambien con `--simular`. Mutacion: `bloquea=false`. T5: `--desde` sin migracion: `rechazada motivo=sin-migracion`. Mutacion: `Err` de `sin_perdida` como verde. T6 (unitario): fichero en `cambiados` da `conserva motivo=cambiado-tras-migrar` con `bloquea`. Mutacion: no mirar `cambiados`.
- C4: T7 (integracion): `--simular` da una linea por fichero de `.git/taskcode/` con `dato=legado a=<migracion>:legado/git-taskcode/<x>`, `cadena.lock` con `dato=regenerado`, `logs/` con `dato=del-proyecto decision=conserva`; instantanea igual. Mutacion: omitir `a=`. T8 (unitario): `Accion::json()` lleva `dato` y `a`. Mutacion: solo en `linea()`.

## Troceo

### Parte a: proyecto, puerta y simular

Duracion estimada: 180 min

TASK-093a (180 min): pasos 1 a 3 y la parte del paso 5 que les toca. C2, C3, C4 y la mitad de proyecto de C1; tests T1 y T3 a T8. Deja `--016 --proyecto` completo.

- [ ] En un proyecto migrado con la 0.16, `tc2 desinstalar --016 --proyecto --desde <sha>` no deja rastro de ella en el proyecto (`.git/taskcode/` borrado; `logs/` y `.claude/` conservados; lo versionado en `develop` sale como orden `git rm` para la persona), con test
- [ ] las tareas y su historial se conservan (`develop`, `taskcodetwo/tareas` y su remota con el mismo sha, y `actualizar --informe` sigue en `perdidos=0`), con test
- [ ] Se niega a desinstalar si el informe sin perdida de `tc2 actualizar --informe` (TASK-212) no esta en verde, con test
- [ ] `--simular` lista cada cosa que borraria y donde quedo su dato (traducido o legado), con test

### Parte b: maquina

Duracion estimada: 120 min

TASK-093b (120 min): paso 4 (plugin, cache del marketplace, status line, hooks, PATH) y la unificacion de `nombra`/`plugins()`. Mitad de maquina de C1; test T2. Depende de 093a.

- [ ] En una maquina con la 0.16, `tc2 desinstalar --016 --maquina` no deja rastro de ella: el plugin y la cache del marketplace salen como orden para la persona, la status line de `taskctl` se quita sin poner otra, los hooks con `taskctl` se avisan y la entrada de `taskctl` del PATH de usuario se quita, con test

## Lo que necesita decision de una persona

1. Forma de la orden: (a) `tc2 desinstalar --016 --proyecto|--maquina` (recomendada); (b) orden nueva `tc2 desinstalar-016`; (c) `tc2 actualizar --desinstalar`.
2. Origen del `<sha>`: (a) `--desde <sha>` explicito, el mismo de `actualizar --informe` (recomendada); (b) deducirlo del trailer `Migrado-desde`.
3. Sin migrar: (a) `--proyecto` siempre exige el informe en verde; `--maquina` no, porque lo que quita es `regenerado` (recomendada); (b) la maquina tambien se niega si algun proyecto no esta migrado (haria falta un dato nuevo).
4. Status line de la 0.16 (el ADR se contradice, punto 6 l. 637 frente a fila 81): (a) quitarla sin poner la de la 2.0 y corregir el punto 6 (recomendada); (b) sustituirla por `tc2 estado --stdin`.
5. Versionados de tipo legado en `develop`: (a) `decision=persona` con `orden=git rm ...` y `dato=legado a=...` (recomendada); (b) commit de tc2 en `develop`; (c) no listarlos.
6. `.git/taskcode/` cambiado tras migrar: (a) bloquea y pide recuperar o copiar antes (recomendada); (b) conservar ese fichero y borrar el resto.
7. Campos: (a) `dato=<tipo>` y `a=<commit>:<ruta>` (recomendada); (b) `dato=legado:<ruta>`.
8. Troceo en 093a y 093b (recomendada) o entera (300 min).
9. Cache del marketplace y `taskctl` en el PATH: (a) orden para la persona para la cache y `PathUsuario` para la entrada de `taskctl` si apunta dentro de la cache del plugin (recomendada); (b) solo listarlas.
10. Borrar con comprobacion de bytes: (a) efecto nuevo `FicheroSi { hash }` que no borra si el fichero cambio desde el plan (recomendada); (b) `Fichero` tal cual con el cerrojo.

Suposiciones no verificadas: estructura de la cache del marketplace de la 0.16 y como llega `taskctl` al PATH (`~/.claude/plugins/`, `HKCU\Environment\Path`); que `migrar::leer_git_taskcode` sea accesible desde `desinstalar`; que las fixtures de `actualizar_proyecto.rs` se puedan mover a `tests/comun/` sin arrastrar helpers privados (`repo_aplicable`, `git_taskcode`, l. 1037-1158).

## Decidido por la persona

Carlos, 2026-12-18 (todas las opciones recomendadas):

1. Troceo en TASK-093a (proyecto, puerta y simular) y TASK-093b (maquina), segun `## Troceo`.
2. Forma: `tc2 desinstalar --016 --proyecto --desde <sha>` y `--016 --maquina`, con `--desde` explicito; cada linea gana `dato=<tipo>` y `a=<commit>:<ruta>`.
3. Status line de la 0.16: se quita sin poner la de la 2.0; se corrige el punto 6 del ADR F1-12.
4. Resto (decisiones 3, 5, 6, 9 y 10): `--proyecto` siempre exige el informe en verde y `--maquina` no; lo versionado de tipo legado en `develop` sale como `decision=persona orden=git rm ...`, sin commit de tc2; `.git/taskcode/` cambiado tras migrar bloquea; cache del marketplace como orden para la persona y `PathUsuario` para la entrada de `taskctl`; borrar con comprobacion de bytes (`FicheroSi { hash }`).
