# Brainstorm testing — TASK-245 (ronda 1)

Pregunta: ¿cómo se demuestra que esto funciona, y cómo envejece?

Fuentes leídas (develop f797d8cd): `tareas/TASK-245/tarea.md`, `tareas/TASK-223/planificacion/plan-final.md` (Troceo, Parte b; Plan de pruebas),
`docs/adr/F11-1-panel-web.md` (§Modo trabajo, §Sección TASK-223, §Suposiciones), `crates/tc2/src/panel/servidor.rs`,
`crates/tc2/src/identidad.rs` (:292-333, :635-713), `crates/tc2/src/plataforma/credenciales.rs` (:186-229), `crates/tc2/src/lib.rs` (:757-768),
`crates/tc2/src/plan/mod.rs:312`, `crates/tc2/src/terminar/mod.rs`, `crates/tc2/tests/{panel.rs,panel_servidor.rs,aprobar.rs,terminar.rs}`,
`crates/tc2/tests/comun/{mod.rs,remoto.rs}`, `crates/tc2/Cargo.toml`. No se ha ejecutado nada (solo lectura, sin cargo).

## Hecho previo que condiciona todo el plan

Un `tc2 approve|finish` lanzado como subproceso por el panel **es agente siempre**, hoy:

- `lib.rs:764` y `credenciales.rs:190` toman `tty` de `stdin().is_terminal()`.
- `credenciales.rs:201`: sin tty, el token de `Rol::Persona` ni se carga.
- `identidad.rs:300-332`: sin tty, `quien_ejecuta` devuelve `Quien::Agente` (o rechaza por caché).
- `identidad.rs:706-713` (`exigir_persona`) y `plan/mod.rs:312`: approve rechaza al agente; finish rechaza en el merge (`github.rs:1127`, `gitlab.rs:1047`).

Consecuencia para las pruebas: **los dos criterios con test pasan en verde con una `accion.rs` que no haga nada**, o que lance el subproceso sin confirmar nada.
El primer criterio porque ningún commit sale nunca; el segundo porque todo es agente. Sin un **control positivo** (con la confirmación concedida y la identidad de persona, sale exactamente un commit), los dos tests de los criterios no demuestran nada. Es la trampa principal de esta tarea; se detalla abajo.

## Qué es observable sin llamar a ningún agente

| Observable | Cómo se lee | Recurso real |
|---|---|---|
| Ningún commit ni ref nueva | `Fixture::huella(bare, clon)` (`tests/comun/mod.rs:205`: refs del bare, refs del clon y `status --porcelain` de los worktrees) antes y después | bare y clon temporales reales, como `aprobar.rs:78/103` |
| Un commit y solo uno, firmado | `Fixture::punta(bare)` (`comun/remoto.rs:171`) más `verify-commit` con `allowed_signers` (`aprobar.rs:60`) | firma SSH real con clave desechable (`f.clave_ssh()`, `con_firma`) |
| Motivo exacto del rechazo | la línea del informe: `approve rechazada id=TASK-001 motivo=identidad rol=persona` (`aprobar.rs:81-84`) y un motivo propio nuevo para «sin confirmación» (p. ej. `motivo=confirmacion`) | informe del contrato |
| Si se pidió la confirmación, cuántas veces y con qué texto | registro del doble de `Confirmador` (vector compartido o fichero) | doble en proceso |
| Si se lanzó el subproceso y en qué orden respecto a la confirmación | registro del doble de `Lanzador` (o del ejecutor) en el **mismo** registro que el confirmador, para ver la secuencia | doble en proceso |
| Si se llamó a `merge_pr` | plataforma falsa `Parcial` de `tests/terminar.rs:173-199` | doble ya existente |
| El veredicto del SO traducido | función pura `veredicto_de(resultado_del_SO) -> Veredicto` | ninguno (tabla) |

Lo que **no** es observable de forma automática: que el aviso real del SO aparezca, que su texto sea el que se construyó y que el agente no pueda pulsarlo. Eso queda como prueba manual de Carlos (ver «Windows Hello» abajo).

## Plan de pruebas, cada una con su mutación

Costura propuesta (la decide arquitectura; aquí solo lo que necesita el test): `accion::ejecutar(verbo, id, &dyn Confirmador, quien: impl Fn() -> Paso<Quien>, &dyn Lanzador)`,
con `Veredicto { Concedida, Denegada, Cancelada, NoDisponible, Error }`. Los tests de los criterios van **a nivel de biblioteca** (como `aprobar.rs` con `como_persona`, `comun/remoto.rs:439`)
y **no** con una variable de entorno que sustituya al confirmador en el binario. Una variable así sería justo lo que el agente pondría (ver «Cómo envejece», E3).

### Criterio 1 — Sin confirmación personal concedida, ninguna acción escribe commit

**T1.1 `sin_confirmacion_ninguna_accion_escribe`** (tabla: `{approve, finish} × {Denegada, Cancelada, NoDisponible, Error}`)
- Repo: `planificada(&f)` más `guardar_plan` (approve); el escenario de `terminar.rs:150-169` (finish).
- Identidad: `Quien::Persona` (sí, persona: así el único motivo posible de rechazo es la confirmación).
- Se afirma: la línea con el motivo exacto de confirmación (no basta «rechazada»); `huella` igual; `Lanzador` con 0 llamadas; `merge_pr` con 0 llamadas.
- Mutaciones que la ponen roja:
  1. `match v { Veredicto::Denegada => rechazar, _ => seguir }`, el `_` comodín que deja pasar `Cancelada`, `NoDisponible` y `Error` (por eso se prueba la tabla entera).
  2. `confirmador.pedir(..).unwrap_or(Concedida)` o `.is_ok()` en vez de comparar con `Concedida`.
  3. Quitar la llamada a `pedir`.

**T1.2 `con_confirmacion_y_persona_sale_un_commit_firmado` (control positivo, obligatorio)**
- Mismo repo; doble que concede; `Quien::Persona` y firma real.
- Se afirma: `approve ok id=TASK-001 commit=` y la punta del bare avanza **en exactamente un commit**, que verifica la firma y lleva el `Plan-Blob`. Para finish, en la plataforma falsa: `merge_pr` llamado una vez con el sha evaluado y la tarea terminada.
- Mutaciones: `ejecutar` devuelve un rechazo o `Ok` sin lanzar nada (que T1.1 y T2.x dejarían en verde); el subproceso no recibe la identidad de persona, o sea la ruta real de hoy sin tty (ver el hecho previo).
- Esta prueba es la que obliga a que la fuente del token y de la clave (decisión de Carlos) tenga una costura testeable. Si la fuente es «una consola nueva con tty», T1.2 solo es manual y los criterios 1 y 2 quedan sin demostrar en automático. Hay que decirlo en el plan.

**T1.3 `la_confirmacion_va_antes_que_el_lanzamiento_y_una_por_accion`**
- Registro compartido de eventos: se espera exactamente `[pedir(approve, TASK-001, <plan-blob>), lanzar(approve, TASK-001)]`.
- Mutaciones: lanzar y después pedir (una confirmación a toro pasado: el commit ya está publicado cuando el SO devuelve `Denegada`); pedir dos veces; pedir con un id o un verbo que no es el lanzado.
- El blob en la petición deja preparada la revalidación de la parte c (TOCTOU) sin probarla aquí.

### Criterio 2 — Con identidad de agente, approve y finish se rechazan aunque la confirmación se conceda

**T2.1 `agente_con_confirmacion_concedida_no_aprueba` (resultado de punta a punta)**
- `quien` devuelve `Quien::Agente(cuenta)`; el doble concede; approve real.
- Se afirma: la línea exacta `approve rechazada id=TASK-001 motivo=identidad rol=persona` y la `huella` igual.
- Aviso de mutación: esta prueba **solo** se pone roja si se quitan las dos comprobaciones, la de `accion.rs` y la de `plan/mod.rs:312`, porque approve ya rechaza al agente por su cuenta. Es red de resultado, no prueba de la comprobación nueva. Por eso hace falta T2.2.

**T2.2 `agente_no_llega_a_lanzar_ni_a_pedir` (comprobación propia de `accion.rs`)**
- Doble de `Lanzador` que **tendría éxito** si se le llamara, y doble de `Confirmador` que concede.
- Se afirma: el `Lanzador` no recibe ninguna llamada. Propuesta: el `Confirmador` tampoco, porque no se le pide el aviso del SO a la persona por una acción que se va a rechazar y así no se acostumbra a aceptar avisos. Es decisión de diseño; si se decide pedir antes, la aserción cambia a «se pidió y no se lanzó».
- Mutación: borrar `exigir_persona` en `accion.rs`, o mover la resolución de identidad después del lanzamiento.
- Para finish es igual, con la plataforma falsa: `merge_pr` con 0 llamadas.

**T2.3 `la_identidad_se_resuelve_en_cada_accion`**
- Dos acciones seguidas sobre el mismo contexto: la primera con `quien` de persona (sale bien), la segunda con `quien` de agente. La segunda se rechaza y se afirma que `quien` se llamó dos veces.
- Mutación: guardar el `Quien` en el contexto del servidor (`OnceLock` o un campo de `Contexto`, `servidor.rs:52`). Es lo que el plan de la 223 rechazó (gana riesgos, «el panel no cachea ni hereda la identidad»).

### Criterio 3 — La confirmación la emite el SO; adenda al ADR

No tiene un test automático honesto: «el agente no puede producirla» no se demuestra con un doble. Lo que sí se automatiza:

**T3.1 `veredicto_del_so_falla_cerrado`** (función pura, en todas las plataformas)
- Tabla con todos los valores del resultado del SO. Con Windows Hello, `UserConsentVerificationResult`: `Verified`, `DeviceNotPresent`, `NotConfiguredForUser`, `DisabledByPolicy`, `DeviceBusy`, `RetriesExhausted`, `Canceled`, más un valor numérico desconocido. Solo `Verified` da `Concedida`.
- Mutación: `_ => Concedida`, o asignar `DeviceBusy`/`RetriesExhausted` a `Concedida`.
- La función tiene que vivir fuera de `#[cfg(windows)]` (recibe el valor numérico) para que corra también en la CI de Linux.

**T3.2 `no_hay_escape_de_entorno_para_la_confirmacion`** (guarda estática)
- Recorre `crates/tc2/src/panel/**` y afirma que las únicas `env::var` son las conocidas (`TC2_PANEL_PRUEBA`, `TC2_PANEL_NAVEGADOR`, las dos que hay hoy: `servidor.rs:30`, `navegador.rs:9`).
- Mutación: añadir `TC2_PANEL_CONFIRMAR` o `TC2_CONFIRMADOR=si` para facilitar los tests.

La adenda al ADR se comprueba en la revisión, no con un test (ver trampa A8).

**Prueba manual de Carlos (se deja escrita en el Resultado con fecha y salida)**
1. Desde el panel real, approve de una tarea de prueba: aparece el aviso del SO, con el verbo y el id construidos a partir de la rama de estado.
2. Cancelar el aviso: sin commit (`git log` de la rama de estado sin cambios).
3. PIN erróneo hasta agotar los intentos: sin commit.
4. Con Hello sin configurar: la acción da `NoDisponible` y no cae a «concedida».
5. Mientras el aviso está abierto, un agente en otra terminal intenta aceptarlo (`SendKeys` o UI Automation sobre la ventana del aviso). Se anota qué pasa. Es un experimento, no se supone el resultado: el análisis de la amenaza es de riesgos; aquí solo se pide que el experimento se haga y quede registrado.

## Qué hace más o menos testeable cada alternativa (decisiones de Carlos)

### Mecanismo de confirmación

| Alternativa | Automatizable | Solo manual | Nota de testing |
|---|---|---|---|
| **Windows Hello** (`UserConsentVerifier`, exige el crate `windows`; no está en `Cargo.toml`) | T1.x y T2.x con un doble del trait; T3.1 (traducción del resultado) | el aviso real y la imposibilidad de imitarlo | En los runners de CI no hay Hello configurado (suposición no verificada): allí solo se prueba que «no disponible» falla cerrado. El módulo con `#[cfg(windows)]` no compila en Linux, así que su lógica pura debe quedar fuera. |
| **Decisión (a) del ADR F11-1** (`:222-227`): la confirmación va en la firma y el merge (`ed25519-sk` con toque, o frase sin caché) | **la más testeable de punta a punta**: la costura es la config de git, que los tests ya usan (`GIT_CONFIG_COUNT`, `aprobar.rs:7-9`). Un `gpg.ssh.program` doble que sale con 1 equivale a «sin toque»; uno que delega en `ssh-keygen` equivale a «concedida». Funciona igual en Windows, Linux y macOS | el toque real de la llave | El criterio 1 ya lo cubre en parte `c3_una_clave_que_no_firma_rechaza_sin_publicar` (`aprobar.rs:172`); lo nuevo es probar que el subproceso **no** recibe una clave ya desbloqueada (sin `SSH_AUTH_SOCK` heredado, si se decide así). Para finish el merge no firma: la confirmación del merge necesita otra costura. |
| Diálogo o consola propios de tc2 (una consola nueva que pide algo) | casi nada | todo | Si el agente puede escribir en esa consola, no hay test que demuestre lo contrario. |
| PIN o contraseña propios de tc2 | todo | nada | Es testeable, pero precisamente porque el agente también puede producirlo: incumple el criterio 3. Que sea fácil de probar aquí es una señal de alarma, no una ventaja. |

### Fuente del token y de la clave del subproceso

| Alternativa | Testeabilidad |
|---|---|
| Heredadas del entorno del panel | Trivial de probar, pero el plan de la 223 la descartó. Si se elige otra fuente, hace falta un test que lance el panel **con** `TC2_TOKEN_PERSONA` en el entorno y afirme que el subproceso no lo recibe (registro del entorno del `Lanzador`). Mutación: `Command::new(..)` sin `env_remove` ni `env_clear`. |
| Almacén del SO (Administrador de credenciales, llavero) leído en cada acción | Buena con un trait `FuenteCredencial` doble. El almacén real solo se prueba a mano. |
| Pedida por tty en una consola nueva | Mala: T1.2 deja de ser automática. |
| Sin token: solo la firma (alternativa a) | approve es testeable de punta a punta; finish no, porque el merge sigue necesitando un token de persona y esa parte vuelve a ser una de las filas anteriores. |

### macOS y Linux

| Alternativa | Testeabilidad |
|---|---|
| **Solo lectura fuera de Windows** | La más barata: un test `#[cfg(not(windows))]` comprueba que la acción responde `no-soportada` sin commit. Mutación: quitar la puerta de plataforma. Corre en la CI de Linux, que es donde se ve. |
| Equivalentes (LocalAuthentication en macOS, polkit o fprintd en Linux) | Multiplica por 3 los adaptadores, las tablas T3.1 y las pruebas manuales. En la CI solo «no disponible». |
| Decisión (a), la firma con llave | La misma prueba sirve para los tres sistemas. |

## Aserciones trampa que hay que evitar en esta tarea concreta

- **A1. Verde por vacuidad.** Hoy el subproceso es agente siempre (hecho previo). Ningún test de los criterios 1 y 2 vale sin T1.2 en verde **en la misma ejecución**. Conviene escribir T1.2 primero y ver que la implementación vacía la pone roja.
- **A2. «Rechazada» sin el motivo.** approve también falla por `sin-personas`, `plataforma` (sin `origin`), `firma`, plan sin 4D o esqueleto (`aprobar.rs:172-228`). Hay que comparar la línea entera, como `aprobar.rs:81-84`, y que el rechazo por confirmación tenga un motivo propio.
- **A3. Comprobar «sin commit» solo en el clon.** Se usa `huella(bare, clon)`, que mira las refs de los dos y el `status` de los worktrees, no `git log` del clon.
- **A4. Un doble que niega por defecto.** Si `ConfirmadorDePrueba::default()` niega, T1.1 pasa aunque nadie lo consulte. El doble se construye siempre con un veredicto explícito y registra las llamadas; T1.1 afirma `pedir == 1`.
- **A5. Contar llamadas sin mirar el orden.** «Se pidió una vez» es compatible con «se lanzó antes de pedir». Por eso T1.3 usa un único registro ordenado.
- **A6. T2.1 tomada como prueba de `accion.rs`.** Pasa por la comprobación de `plan/mod.rs:312`. Se declara como red de resultado y se acompaña de T2.2.
- **A7. Tests de Windows que en Linux no corren y cuentan como verdes.** Los tests del adaptador real llevan `#[ignore = "manual: Windows Hello, prueba de Carlos"]`, no un `#[cfg(windows)]` silencioso. La lógica pura (T3.1) corre en todas las plataformas.
- **A8. El criterio 3 «probado» con un grep del título de la adenda en el ADR.** Sería un Disfraz (Regla 4D). La adenda se revisa leyéndola: alternativas, decisión y motivo, y si contradice la decisión (a) de `F11-1:212-227` (un Confirmador delante del endpoint «NO cumple RR-04»), lo dice y lo resuelve.
- **A9. «Sin commit» leído antes de que la acción termine.** Si la parte c hace la acción asíncrona, se espera al estado final del trabajo antes de leer la `huella`. En la parte b, síncrona, no aplica, pero conviene dejar el test sin carreras ya desde ahora.
- **A10. Un servidor real con puerto para criterios que son lógica.** Los tests de `panel_servidor.rs` cuestan procesos y puertos (y en Windows, `tc2.exe` bloqueado si queda huérfano, `servidor.rs:27-29`). Los criterios 1 y 2 van a nivel de biblioteca; el servidor real queda para la parte c (POST, `Origin`).

## Qué pruebas existentes cambian de expectativa

- `panel_servidor.rs:603 solo_get_y_head`: si la parte b no monta POST (el troceo lo deja a la parte c), **no cambia**, y sigue siendo la red que garantiza que la parte b no abre escritura HTTP por la puerta de atrás. Si se adelantara POST, cambiaría el `Allow` y habría que separar los casos de `/api/v1/panel` y de `/api/v1/accion`.
- `panel.rs:676 panel_no_escribe_nada`: no cambia; es la red del modo lectura. Si `accion.rs` se engancha al arranque del panel, esta prueba es la que avisa.
- `aprobar.rs:74 c1_el_agente_no_aprueba...` y `aprobar.rs:120 c3_la_persona_aprueba...`: no cambian; son la base que T2.1 y T1.2 reutilizan (`planificada`, `guardar_plan`, `como_persona`, `con_firma`). No se duplican: se llaman.
- `terminar.rs` (plataforma falsa `Parcial`, `finish` en `:173`): no cambia; se reutiliza para la rama de finish de T1.1, T1.2 y T2.2.
- `identidad.rs:775 bot_nunca_asignado_y_sin_tty_es_agente`: **cambia de expectativa si** la decisión sobre la fuente del token introduce otra forma de ser persona sin tty, por ejemplo «persona por confirmación del SO». Si cambia, se reescribe con el caso nuevo explícito y se mantiene el caso «sin tty y sin confirmación: agente». Nunca se afloja quitando la aserción.
- `panel_servidor.rs:499/514` (reutilización de `panel.json`): no cambian en la parte b; en la parte c, un panel en `MODO_LECTURA` reutilizado no puede dar escritura (riesgos), y eso será una expectativa nueva, no un cambio de estas.

## Cómo envejece

- **E1. Una acción nueva que no pasa por el Confirmador.** El ADR F11-1 (`:297-317`) ya anuncia `start`, `new`, ordenar... Propuesta: un único `enum Verbo` y T1.1 y T2.2 iterando `Verbo::TODOS`, con un `match` exhaustivo en el test (sin `_`) para que una variante nueva no compile hasta tener su caso. Mutación: añadir `Verbo::Start` con un camino directo al `Lanzador`.
- **E2. El crate `windows` cambia el enum del resultado** (versión nueva, valor nuevo). T3.1 con «valor desconocido da Denegada» lo cubre; sin ese caso, un valor nuevo podría acabar en `Concedida` por un `_`.
- **E3. El doble se cuela en producción.** Dentro de seis meses alguien añade `TC2_PANEL_CONFIRMADOR=prueba` para un E2E cómodo. T3.2 lo para. Es la regresión más probable y la más grave, porque convierte el criterio 3 en falso sin romper ningún otro test.
- **E4. Cambia `identidad::resolver`.** Por ejemplo, la detección de tty, o un modo «agente con permiso». T1.2 y T2.1 dependen de que la ruta real siga siendo la que se prueba. Si T1.2 se escribe con `Quien::Persona` inyectado (como `aprobar.rs`), no ve un cambio en la resolución real. Hace falta un test de la resolución por acción con la fuente decidida (T2.3 más el test del entorno del `Lanzador`).
- **E5. Los tiempos de finish.** finish espera a la CI y a la merge queue (`terminar.rs:1253`). Los tests usan la plataforma falsa; uno que llamara a la red real se volvería frágil e iría a `plataforma_e2e.rs` con `#[ignore]`.
- **E6. La prueba manual no se repite.** El aviso real del SO solo lo valida Carlos una vez. Propuesta: dejar el guion del paso manual en `docs/` y que el `doctor` o la release recuerden repetirlo al subir la versión del crate `windows`. Si no, la garantía del criterio 3 caduca en silencio.
- **E7. La CI de Linux nunca ve el código de Windows.** Si el adaptador real solo compila con `cfg(windows)`, un `cargo clippy` en Linux no lo ve. Conviene un trabajo de CI en Windows que al menos lo compile, aunque no lo ejecute.
