# Plan — TASK-245: F11-9b Confirmacion personal y accion de una tarea desde el panel

(Lo consolida el unificador a partir de 3 roles: arquitectura, riesgos y testing. Ronda 1. No faltó ninguna salida. Los desacuerdos se señalan, no se promedian. Rutas y líneas de `develop` f797d8cd; las citas marcadas «(unificador)» las ha comprobado el unificador leyendo el fichero. Plan de referencia: `tareas/TASK-223/planificacion/plan-final.md`, «Troceo», parte b (l. 52-53), y las tres decisiones humanas que dejaba abiertas (l. 44-47), que Carlos tomó el 2026-12-24 y están en «Decisiones de la persona».)

### Hechos que condicionan todo (medidos por los roles; los tres coinciden)

- **La clave de firma de Carlos no tiene frase de paso**: `gpg.format=ssh`, `user.signingkey=…\.ssh\id_ed25519.pub`, tipo `ssh-ed25519`; `ssh-keygen -y -P <frase-incorrecta>` sale con 0; `ssh-agent` `Stopped/Disabled` (arquitectura hecho 3, riesgos «hecho previo», medido en la máquina). Hoy cualquier proceso del usuario, el agente incluido, firma un `approve` como Carlos sin panel, sin diálogo y sin terminal. La decisión (a) de F11-1 (`docs/adr/F11-1-panel-web.md:222-227`, unificador) y D4a/D4b de F1-6 **no están en vigor en esta máquina**; la fila A4 de F1-8 (`F1-8-…:73`, unificador) está abierta de hecho.
- **Un subproceso del panel es agente siempre**: `tty` sale de `stdin().is_terminal()` (`lib.rs:649`, `:764`, unificador); sin `tty` el token de persona ni se carga (`credenciales.rs:201`, unificador) y `quien_ejecuta` devuelve `Quien::Agente` (`identidad.rs:308-332`, unificador). Con stdin heredado, la identidad dependería de quién arrancó el panel, no de quién pulsó (arquitectura hecho 2, riesgos 8). Consecuencia de testing: **los criterios 1 y 2 pasan en verde con un `accion.rs` vacío**; sin control positivo no demuestran nada.
- **`finish` no exige a la persona** (riesgos CRÍTICO 2, comprobado por el unificador): `terminar::paso` toma `(e.base.quien)()` (`terminar/mod.rs:257`) solo para `decidido_por`; la persona solo se exige en el adaptador al mergear (`github.rs:1127`, `gitlab.rs:1047`, riesgos). En `modo_revision: local` (el de este repo) `finish` no mergea y **pasa con identidad de agente**. Los tests de `tests/terminar.rs` lanzan `finish` como agente (`fn ana() -> Ok(Quien::Agente(..))`, `:100-102`, unificador).
- **`ENTORNO_QUITADO` solo quita `GIT_*`** (`git/puerto.rs:269-276`, aplicado en `:643`, unificador): un `TC2_TOKEN_*` del proceso llega a git y a sus hooks (riesgos 3d).
- **`vivo::confirmado` se fía de `panel.json`** (`panel/vivo.rs:116-119`, unificador): reutiliza el panel si el servidor que dice el fichero contesta el `id` y el `nonce` del propio fichero, y no mira `modo` (riesgos CRÍTICO 4).
- **`finish` no firma**: el único `Sello::Firmado` está en `plan/aprobar.rs:171`, `:379` (arquitectura hecho 5, unificador).
- OpenSSH del sistema `OpenSSH_for_Windows_9.5p2` en `C:\WINDOWS\System32\OpenSSH`; `webauthn.dll` presente (arquitectura y riesgos, medido). **Sin verificar**: que Windows Hello acepte `ecdsa-sk` sin llave física, que el diálogo salga cuando firma un proceso sin consola, y que GitHub marque «Verified» una firma `sk-ecdsa`.

## Enfoque propuesto

Duracion estimada: 330 min (de la rama abierta al cierre. Señales: fase 0 con Carlos ≈ 30 min; `presencia.rs` con su lógica pura y el firmador real ≈ 60 min; camino confirmado en `approve`/`finish` y rechazo del agente en `finish` ≈ 60 min; `ENTORNO_QUITADO` y su test de binario ≈ 20 min; `panel/accion.rs` ≈ 35 min; tests de los tres criterios con control positivo ≈ 50 min; adendas F11-1, F1-6, F1-8 y referencia ≈ 35 min; revisión por pares de riesgo alto y prueba manual de Carlos ≈ 40 min. La estimación de la tarea, [96, 146], no cuenta la fase 0, el rechazo nuevo de `finish` ni el cambio de `ENTORNO_QUITADO`, que salieron de riesgos.)

**La idea en una frase**: la confirmación personal **no es un «sí» delante del subproceso, es una firma con la clave de firma protegida** (Windows Hello vía `ecdsa-sk`, o frase sin caché), pedida **dentro del proceso hijo** que hace la operación; solo después de esa firma el hijo lee el token de `gh`, resuelve la identidad y exige a la persona. El panel no guarda ni hereda identidad ni secretos, y se niega a actuar si la clave no está protegida.

Por qué así (riesgos CRÍTICO 1, aceptado por el unificador): una confirmación que solo devuelve «sí» en un proceso del mismo usuario la sortea el agente parcheando el proceso, sustituyendo `tc2.exe` o firmando sin panel con la clave en claro. Solo resiste la que **libera un secreto** que el agente no tiene: la firma con la clave `-sk` exige el gesto de Hello en cada uso, y con ella el `approve` que GitHub da por «Verified» ya no lo puede producir el agente, ni desde el panel ni fuera de él. Es exactamente la decisión (a) de F11-1, que esta tarea por fin pone en vigor.

No se trocea (tc2 no tiene `trocear` y los criterios no se editan): **siete fases internas ordenadas**, cada una con sus tests antes de pasar a la siguiente. La fase 0 va primero porque todo el diseño cuelga de una suposición sin verificar; si cae, se replanifica antes de escribir código.

### Fase 0 — prueba mínima de la clave protegida (parada 1 de Carlos; pasos exactos en «Decisiones de la persona»)

Verifica, en este orden y sin código de tc2: (1) `ssh-keygen -t ecdsa-sk` del OpenSSH del sistema crea la clave con Windows Hello sin llave física; (2) `ssh-keygen -Y sign` con esa clave pide Hello y `-Y verify` da `Good signature`; (3) `git commit-tree -S` lanzado desde un proceso con `stdin` nulo y sin consola hace salir el diálogo de Hello; (4) GitHub marca «Verified» un commit firmado con ella. Si (1) falla, la vía es la clave actual con frase de paso sin caché y se repiten (2)-(3) con la frase, comprobando además si el aviso de la frase sale sin consola (si no sale, la acción falla cerrada y el panel solo sirve arrancado desde la terminal de Carlos: se dice). Si fallan las dos vías, **se para y se replanifica** (no hay forma honesta de cumplir el criterio 3).

### Fase 1 — `crates/tc2/src/presencia.rs` (nuevo, fuera de `panel/` porque lo usan `approve` y `finish`)

1. `Desafio { verbo, id, version, nonce }`: `version` es el `Plan-Blob` de la tarea en `approve` y la punta de la rama de la tarea en `finish`, leídos de la rama de estado por el propio hijo (regla 4 de la sección TASK-223 de F11-1: el texto no sale de datos que escriba el agente); `nonce` con `vivo::aleatorio_hex` (`panel/vivo.rs:54`). Se serializa en un texto fijo que es lo que se firma.
2. `Veredicto { Concedida(Firma), Denegada, NoDisponible, ClaveSinProteger, Error }`. Solo `Concedida` deja seguir; el resto falla cerrado con su motivo (testing T1.1, riesgos 11).
3. `trait Confirmador { fn confirmar(&self, d: &Desafio) -> Veredicto }`. Implementación real `FirmaSsh`:
   - fuera de Windows (`cfg!(not(windows))`) devuelve `NoDisponible` (decisión 3);
   - comprueba la protección de la clave (punto 4) antes de pedir nada;
   - firma el texto del desafío con `C:\Windows\System32\OpenSSH\ssh-keygen.exe -Y sign -n tc2-confirmacion -f <user.signingkey>` por **ruta absoluta del sistema** (no `gpg.ssh.program` ni el `ssh-keygen` del `PATH`, que puede ser el de Git sin soporte de Hello o un envoltorio del agente);
   - verifica la firma con `ssh-keygen -Y verify` contra un `allowed_signers` temporal con la pública de `user.signingkey` **sin** `no-touch-required`, así que una firma `-sk` sin el bit de presencia no pasa.
4. Funciones puras (corren en todas las plataformas, testing T3.1 y «A7»):
   - `proteccion_de(tipo_de_clave, abre_sin_frase, en_agente) -> Proteccion { Fido, Frase, SinProteger }`: `sk-ecdsa-sha2-nistp256@openssh.com` y `sk-ssh-ed25519@openssh.com` son `Fido`; una clave que abre con una frase aleatoria (`ssh-keygen -y -P <aleatoria>`, la comprobación de riesgos) es `SinProteger`; con frase pero listada en `ssh-add -L` es `SinProteger` (frase cacheada); tipo desconocido, `SinProteger`. El firmador real recoge los tres datos; la tabla decide.
   - `disponible(es_windows: bool) -> bool`.
5. `trait FuenteToken { fn token_persona(&self, host: &str) -> Result<Secreto, Informe> }`. Real `GhAuthToken`: `gh auth token --hostname <host de origin>` (TASK-191: el token solo va al host de origin) con `GH_TOKEN` y `GITHUB_TOKEN` quitados del entorno de ese `gh`, salida capturada, nunca a disco ni a log. **No** usa `TC2_GH` (`actualizar_cli.rs:108`): sería una variable de escape para el agente (F1-8 adenda TASK-247, vía D).
6. Textos en `crates/tc2/src/i18n/catalogo/` (un módulo nuevo `presencia.rs` o en `identidad.rs`, según el catálogo).

### Fase 2 — el camino confirmado en `approve` y `finish`

1. **Flag `--confirmar so`** en `tc2 approve TASK-NNN` (solo el `approve` simple: con `--hito` o `--pedir-cambios` se rechaza, `motivo=uso`) y en `tc2 finish TASK-NNN`. Es una **petición**, no una prueba: el hijo hace el gesto él mismo. Ninguna variable de entorno ni configuración lo activa ni lo sustituye (testing T3.2, E3).
2. **`resolver_quien` confirmado** (`lib.rs:759-768` gana una variante, unificador): con `--confirmar so`, `quien` sale de `presencia::quien_confirmado(desafio, &dyn Confirmador, &dyn FuenteToken, resolver)`, que hace **en este orden**: confirmar → (solo con `Concedida`) leer el token de `gh` → `credenciales::de_entorno_con(lector, true)` con un lector que da ese token para `TC2_TOKEN_PERSONA` e ignora el `TC2_TOKEN_PERSONA` del entorno (`credenciales.rs:196`) → `identidad::resolver` (verifica la cuenta por la API y la lista de personas) → `identidad::exigir_persona` (`identidad.rs:706`). `Entorno.tty` **no cambia de significado** en el resto de órdenes (desacuerdo 3): el «es como si hubiera terminal» solo nace dentro del proceso que acaba de recibir `Concedida` para ese desafío, y no se propaga por entorno.
3. **Rechazos** (línea de contrato, aditivos): `rechazada motivo=confirmacion` (denegada, cancelada o la firma no verifica), `motivo=confirmacion-no-disponible` (macOS, Linux, o Hello sin configurar), `motivo=clave-sin-proteger`, `motivo=identidad rol=persona` (la de hoy). Ninguno hace `fetch` de escritura, transacción ni lectura del token antes del gesto (criterio 1 y decisión 2).
4. **`approve`**: el `Plan-Blob` que va a sellar (`plan/aprobar.rs`) se compara con la `version` del desafío; distinto: `rechazada motivo=version-cambiada` sin commit (riesgos 9b; la revalidación del lote es de la parte c). La firma del commit (`Git::ejecutar_firmado`, `puerto.rs:561`) no cambia y **pide el gesto otra vez**: un `approve` desde el panel son dos gestos (desacuerdo 7).
5. **`finish`**: en el camino confirmado, `exigir_persona` explícito antes de nada (riesgos CRÍTICO 2: hoy no existe), y **solo en `modo_revision: local`**; en `Ci`, `rechazada motivo=modo-revision modo=ci` (desacuerdo 5). El `finish` de terminal sin `--confirmar so` no cambia en esta tarea (seguimiento, «Riesgos aceptados»).

### Fase 3 — los tokens no llegan a los hijos de git (`git/puerto.rs:269`)

`ENTORNO_QUITADO` gana las tres variables de token, tomadas de `Rol::variable` (`credenciales.rs:41-47`) y no copiadas a mano (Regla 4D). Así ni `git` ni sus hooks (`Commit|Push`, riesgos 3d) reciben `TC2_TOKEN_*`, venga del panel, de la terminal o del vigilante.

### Fase 4 — `crates/tc2/src/panel/accion.rs` (nuevo; sin POST, que es la parte c)

1. `accion::ejecutar(verbo, id, &dyn Lanzador) -> Informe`: `Verbo { Approve, Finish }` cerrado (testing E1: los tests iteran `Verbo::TODOS` con `match` sin `_`).
2. Precondiciones, todas antes de lanzar: `presencia::disponible` (si no, `confirmacion-no-disponible` sin lanzar); `id` validado con un patrón estricto de id de tarea y pasado como un solo argumento (riesgos 9c: `--algo` o `TASK-1 TASK-2` no cambian la orden); la protección de la clave con la misma `proteccion_de` (el panel se niega con `motivo=clave-sin-proteger`, decisión 1).
3. Orden del hijo: `std::env::current_exe()` (no `tc2` del `PATH`), argumentos `[verbo, id, "--confirmar", "so"]`, `stdin` nulo, entorno sin `TC2_TOKEN_*`, `GH_TOKEN`, `GITHUB_TOKEN`, `SSH_ASKPASS`, `SSH_ASKPASS_REQUIRE` ni `SSH_AUTH_SOCK`. Se devuelve **solo la línea de contrato** del hijo; el stderr no se reenvía (riesgos 10: rutas de clave, URL del remoto). Tope de espera con `kill` del hijo (sin Job Object: exigiría el crate `windows`, ver «Riesgos aceptados»).
4. La identidad **no** se resuelve ni se guarda en el panel: cada acción lanza un hijo que la resuelve (testing T2.3; plan de la 223, «gana riesgos»).
5. `trait Lanzador` con la implementación real sobre `std::process::Command` y un doble en los tests.

### Fase 5 — adendas (criterio 3)

1. **Adenda «TASK-245 (F11-9b)» en `docs/adr/F11-1-panel-web.md`**: alternativas (crate `windows` con `UserConsentVerifier`; PowerShell con WinRT; Hello en la clave de firma `ecdsa-sk`; frase sin caché; diálogo o consola propios), decisión de Carlos y motivo. Dice en claro:
   - la confirmación la emite el SO (Windows Hello vía `webauthn.dll`, pedido por el `ssh-keygen` de System32) al usar la clave de firma; en el respaldo con frase, la pide el OpenSSH del sistema y es más débil (lectura de teclado por un proceso del mismo usuario);
   - por qué el agente no puede producirla: PIN o biometría que no conoce, en un diálogo que pinta el SO;
   - **lo que no garantiza** (límites honestos, riesgos 1, 5, 6): el agente tiene herramientas de navegador y de pantalla (`claude-in-chrome`, `playwright`, `computer-use`, captura de UI) con las que puede pulsar el botón del panel con la cookie de Carlos y hacer clic en cualquier diálogo que solo pida un clic; no puede dar el PIN ni la huella. El aviso de Hello **no dice qué tarea se confirma**: si Carlos confirma un gesto que lanzó el agente a la vez, o en una página falsa, la firma es del agente (contención en «Riesgos aceptados»). El agente puede saltarse el panel (A5, un `tc2` compilado por él, una consola que fabrica `tty`); la garantía de `approve` es que GitHub solo da por buena la firma de una clave protegida, y eso exige que la clave vieja sin proteger deje de ser clave de firma en GitHub (parada 1, paso 7);
   - **`Origin` no es prueba de RR-04** (riesgos 7): cierra CSRF desde otra web y la parte c lo exige en POST, pero `curl -H "Origin: …"` con el token de `panel.json` pasa. El test de la parte c «POST sin `Origin` → 403» se presenta como defensa CSRF, nunca como prueba de persona;
   - **`panel.json` falsificable** (riesgos CRÍTICO 4): requisito para la parte c, que es la que arranca el modo trabajo: un panel de trabajo **nunca** se reutiliza por `panel.json`, siempre arranca uno nuevo e imprime la URL en la terminal de quien lo lanza, y `vivo::confirmado` compara `modo`. En la parte b no hay modo trabajo que reutilizar, así que no se escribe código para un modo que no existe (Regla 4D, Diluvio);
   - `finish` desde el panel solo en `modo_revision: local` y por qué;
   - qué contradice y cómo resuelve la sección «Modo trabajo» (`:212-227`): no la contradice, la cumple (el Confirmador **es** la firma).
2. **Adenda corta en `docs/adr/F1-6-identidades-agente-revisor-persona.md`** (D5): la persona sin terminal solo en el camino `--confirmar so`, con el token leído tras el gesto; D4a puesta en vigor con Hello en lugar de llave física (o D4b si la fase 0 lo decide); rotación de la clave y qué pasa con las aprobaciones firmadas con la vieja.
3. **Adenda en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`**: A4 pasa a contenida (con la clave vieja retirada de GitHub como clave de firma; si no, sigue abierta fuera del panel); **A5 sigue abierto**: el token no es la confirmación; leerlo en el hijo tras el gesto acorta su exposición (segundos, en un proceso) pero cualquier proceso del usuario puede ejecutar `gh auth token`; token propio cifrado (alternativa 2B de arquitectura) = seguimiento. `ENTORNO_QUITADO` con `TC2_TOKEN_*`. La lista de límites del punto 1.
4. `docs/referencia*.md`: el flag nuevo de `approve` y `finish` y los motivos nuevos (como en TASK-237, regenerado con su herramienta).

### Fase 6 — revisión por pares (riesgo alto) y prueba manual de Carlos (parada 2)

Revisor independiente que reproduce. La prueba manual (guion en «Plan de pruebas») la hace Carlos con su Hello; el resultado, con fecha y salida, va al `## Resultado`.

## Reutilizacion (Regla 4D)

- `identidad::exigir_persona` y `sin_persona` — `crates/tc2/src/identidad.rs:706`, `:689` (unificador) — usos: `plan/mod.rs:312` (`approve`, unificador), `confianza::orden` (TASK-248, F1-8:1153-1161). El camino confirmado de `approve` y `finish` los llama; no se escribe otra línea de rechazo de identidad.
- `identidad::resolver` / `quien_ejecuta` — `identidad.rs:635`, `:292` (unificador) — sin cambios: el camino confirmado les pasa unas credenciales con el token de `gh` y `tty=true`; la verificación de la cuenta por la API y la lista de personas son las de siempre.
- `credenciales::de_entorno_con(leer, tty)` — `plataforma/credenciales.rs:196` (unificador) — usos: `de_entorno` (`:187`) y los tests. Su costura de lector inyectado es la que se usa para meter el token de `gh` sin tocar el entorno del proceso; no se crea un proveedor de credenciales nuevo.
- `Rol::variable` — `credenciales.rs:41-47` (unificador) — usos: `de_entorno_con` (`:230`) y `tests/comun/lanzador.rs:33` (que ya quita las variables por rol). `ENTORNO_QUITADO` y el entorno del hijo de `accion.rs` se construyen desde ahí, no con cadenas copiadas.
- `ENTORNO_QUITADO` — `git/puerto.rs:269`, aplicado en `:643` (unificador) — se amplía en su sitio.
- `lib.rs::resolver_quien` — `:759-768` (unificador) — único sitio donde se calcula `quien` de una orden de tarea; gana la variante confirmada, no se duplica en `approve` y `finish`.
- `Git::ejecutar_firmado` y `Sello::Firmado` — `git/puerto.rs:561`, `plan/aprobar.rs:171`, `:379` (unificador) — la firma del commit de `approve` no cambia: con la clave `-sk` pide el gesto por sí sola (decisión (a) de F11-1).
- `vivo::aleatorio_hex` — `panel/vivo.rs:54` (unificador) — el `nonce` del desafío; no otro generador.
- Invocación de `gh` como subproceso — `actualizar_cli.rs:413` (`auth status`, unificador) — mismo patrón para `auth token`. **No** se reutiliza `gh_de_variable` (`:114`): honra `TC2_GH`, que aquí sería una vía de escape.
- Tests: `Fixture::huella` (`tests/comun/mod.rs:205`, unificador), `Fixture::clave_ssh` (`:188`), `planificada`, `con_firma` (`tests/comun/remoto.rs:276`, `:258`), `como_persona` (`:439`), `c1_el_agente_no_aprueba…` y `c3_una_clave_que_no_firma_rechaza_sin_publicar` (`tests/aprobar.rs:74`, `:172`), la plataforma falsa de `tests/terminar.rs:173-199` y `ana()` (`:100`), y el arnés de binario de `tests/git_binario.rs:15-27`. Se llaman; no se copian (testing).
- **Nuevo, y por qué no sirve lo que hay**:
  - `presencia.rs`: no hay ningún `Confirmador`, desafío ni firmador de desafíos (buscado en la 223: 0 usos de `Confirmador`/`UserConsentVerifier`; el unificador repite la búsqueda de `ssh_signing_keys`, `allowed_signers` y `sk-` en `src/`: 0). La firma del commit (`ejecutar_firmado`) firma un árbol, no un texto con namespace, y pasa por `gpg.ssh.program`, que escribe el agente.
  - `panel/accion.rs`: en `panel/` no hay ejecutor; `navegador.rs:22` lanza un proceso, pero sin contrato, sin entorno limpio y sin línea de vuelta.
  - **No** se crea `panel/confirmacion.rs` (lo preveía el plan de la 223): la confirmación vive en la operación, no en el panel (arquitectura; F11-1:212-221).
  - **No** se crea un enum `Presencia` en `identidad::Entorno` (propuesta de arquitectura): ver desacuerdo 3.

## Desacuerdos entre roles, y como se resuelven

1. **Mecanismo de la confirmación.** Arquitectura: 1A + 1C, crate `windows` con `UserConsentVerifier` en las dos operaciones más la clave `ecdsa-sk` en la firma. Riesgos: `UserConsentVerifier` como booleano es CRÍTICO (Disfraz); ninguna dependencia; la confirmación es el toque de la clave `-sk`, y el panel se niega si la clave no está protegida. Testing: la vía de la firma es la más testeable de punta a punta. **Gana riesgos** (y la decisión 1 de Carlos): un «sí» del SO en un proceso del mismo usuario no libera ningún secreto; la firma sí. Arquitectura acierta en que 1C sola solo cubre `approve` (hecho: `finish` no firma); se resuelve con la firma de un **desafío** en las dos operaciones (fase 1), que no necesita dependencia.
2. **Dónde va el gesto.** Arquitectura: en la operación, en el hijo. Testing: `accion::ejecutar` pide la confirmación y luego lanza (T1.3). **Gana arquitectura**: lo exige la decisión 2 (el token solo en el hijo y tras el gesto) y es lo único que no depende de quién arrancó el panel. T1.3 de testing se reescribe como «el gesto va antes que el token, en el hijo».
3. **Cómo se dice «persona sin terminal».** Arquitectura: `Entorno.tty: bool` pasa a `Presencia::{Terminal, ConfirmadaSo, Ninguna}` en todas las órdenes; ella misma advierte que es el cambio más peligroso y propone la alternativa segura si no se puede garantizar de forma estructural. Riesgos: el `tty` no es frontera. **Gana la alternativa segura de arquitectura**: `tty` no cambia en el resto de órdenes (`confiar`, `dependencias`, `espejo`, `identidad`); solo `resolver_quien` confirmado construye credenciales de persona, y solo tras `Concedida` en ese proceso. Menos superficie y ningún test existente cambia de expectativa (`identidad.rs:775`, testing).
4. **¿El criterio 2 sale «sin código nuevo»?** Arquitectura: sí, `exigir_persona` ya rechaza al agente. Riesgos: no en `finish`. **Gana riesgos** (comprobado por el unificador, hecho 3): sin el rechazo nuevo, el test del criterio 2 para `finish` pasa con el código de hoy solo porque el hijo es agente y no hay a quién rechazar; con el control positivo y una identidad de agente, `finish` cerraría.
5. **Botón de `finish` en `Ci`.** Arquitectura: `approve` y `finish` sin distinguir modo. Riesgos: solo en `modo_revision: local` mientras A5 siga abierto. **Gana riesgos**, con dos motivos más del unificador: en `Ci` `finish` espera CI y cola de merge durante minutos, que pide el trabajo asíncrono de la parte c, y el merge en `develop` no tiene vuelta atrás. En `local` el paso irreversible lo hace la persona en la plataforma y `finish` solo registra.
6. **Fuente del token.** Arquitectura: 2A (`gh auth token` en el hijo tras el gesto) ahora y 2B (token propio cifrado con Hello) después. Riesgos: almacén del SO leído por el hijo, nunca en el entorno ni en argumentos, quitado de los hijos de git, y decir que el token no es la confirmación. Testing: costura `FuenteToken`. **Sin desacuerdo real**; lo cierra la decisión 2 de Carlos: 2A con las condiciones de riesgos y la costura de testing; 2B es seguimiento.
7. **Cuántos gestos tiene un `approve`.** No lo trató ningún rol; lo fuerza la decisión 2: el token (y con él la identidad) solo existe tras el gesto, y la firma del commit necesita la identidad. **Se aceptan dos gestos** (desafío y commit). Fusionarlos exigiría reordenar `approve` (firmar antes de resolver quién) y sale caro; seguimiento si molesta.
8. **¿Pedir el gesto a una acción que se va a rechazar por identidad?** Testing (T2.2) propone no pedirlo. **No se puede**: la identidad sale del token y el token solo tras el gesto (decisión 2). T2.2 se reescribe: con identidad de agente, el gesto se pide, el token se lee y no se escribe nada.
9. **Matar el árbol del hijo.** Riesgos: Job Object con `KILL_ON_JOB_CLOSE` para que no quede un `ssh-keygen` huérfano esperando el gesto. **Gana la decisión 1 de Carlos** (sin dependencias nuevas, y el Job Object exige el crate `windows` o `windows-sys` directo): tope de espera y `kill` del hijo; el nieto huérfano queda como riesgo aceptado (el diálogo de Hello caduca solo; no verificado cuánto).
10. **`Origin` y `panel.json`.** El plan de la 223 presentaba «POST como curl, sin `Origin`, 403» como prueba de persona; riesgos dice que es defensa CSRF. **Gana riesgos**; los dos puntos van a la parte c como requisitos escritos en la adenda (fase 5), porque la parte b no monta POST ni modo trabajo.
11. **macOS y Linux.** Los tres roles recomiendan solo lectura. **Sin desacuerdo**; el nombre del motivo lo fija Carlos: `confirmacion-no-disponible` (riesgos), no `presencia so=no-soportado` (arquitectura).

**Alarma**: los roles discrepan en ocho puntos con argumentos propios y coinciden en los hechos medidos (la clave sin frase, el hijo siempre agente), que es lo esperable de lecturas independientes del mismo código. No hay señal de contexto copiado.

## Riesgos aceptados y que los contiene

- **El aviso de Hello no dice qué se confirma; carrera del gesto** (riesgos 5, 13). El agente puede lanzar su propio `tc2 approve TASK-B --confirmar so` (o un `ssh-keygen -Y sign`) mientras Carlos confirma la A. Contiene: el desafío ata verbo, id, versión y `nonce`, y `approve` rechaza si el `Plan-Blob` cambió; la línea que vuelve dice qué id se hizo; un `approve` no querido se neutraliza con un plan v2 y, si hace falta, rotando la clave (riesgos «Vuelta atrás», queda escrito en la adenda). Seguimiento: un trailer de origen en el commit de estado para detectar lo hecho desde el panel.
- **Herramientas de navegador y pantalla del agente** (riesgos 6): pueden pulsar el botón y cualquier diálogo de un solo clic; no dan PIN ni huella. Límite escrito, no contenido más allá del gesto.
- **Respaldo con frase de paso**: un proceso del mismo usuario puede leer el teclado o la consola (riesgos 5). Más débil que Hello; se dice en la adenda y se usa solo si la fase 0 descarta Hello.
- **A5 abierto**: cualquier proceso del usuario ejecuta `gh auth token`. Leerlo en el hijo tras el gesto acorta la exposición; no cierra A5. Seguimiento: token propio cifrado con Hello (2B de arquitectura) y `gh` sin token guardado.
- **`finish` de terminal sin persona en `local`** (riesgos CRÍTICO 2, fuera del panel): esta tarea lo cierra en el camino confirmado; la orden de terminal sigue aceptando al agente porque media batería de tests y el flujo actual lo usan (`tests/terminar.rs:100`). Seguimiento con tarea propia: `finish` exige persona siempre.
- **Clave vieja**: mientras `id_ed25519` siga dada de alta como clave de firma en GitHub, el agente puede firmar un `approve` «Verified» fuera del panel (A4). La parada 1 incluye retirarla; si Carlos no la retira, la adenda dice que A4 sigue abierta fuera del panel.
- **Sustitución de la clave en la configuración**: el agente puede poner su propia clave con frase en `user.signingkey` para pasar la puerta del panel. No gana nada que no tenga ya: GitHub no verificará su firma como de Carlos y `finish` en `local` ya lo puede lanzar sin panel (punto anterior). Se escribe como residuo.
- **Hijo huérfano**: sin Job Object, un `ssh-keygen` puede sobrevivir al panel esperando el gesto (desacuerdo 9). Contiene: tope de espera y `kill` del hijo; el diálogo de Hello caduca solo (no verificado cuánto: se anota en la prueba manual).
- **Rotación de la clave**: las aprobaciones viejas firmadas con `id_ed25519` tienen que seguir verificando tras retirarla (riesgos, compatibilidad). **No verificado**: que GitHub conserve «Verified» en commits de una clave borrada. La parada 1 lo comprueba en un `approve` viejo antes de dar por buena la retirada; si se pierde, se vuelve a dar de alta y se replantea con Carlos.
- **Proyectos 0.16** (riesgos, compatibilidad): sin bandeja ni modo trabajo (F11-1:237-242). `accion.rs` no se engancha al panel en esta parte; la parte c lo respeta.
- **Suposiciones sin verificar que tumban el diseño** (fase 0): Hello con `ecdsa-sk` sin llave física; el diálogo sin consola; «Verified» de GitHub con `sk-ecdsa`. Si caen las dos vías, se replanifica.

## Plan de pruebas

Presupuesto de 1 a 3 tests nuevos por criterio. La decisión 2 (token y entorno), que no tiene criterio propio, lleva su bloque. Los criterios 1 y 2 van **a nivel de biblioteca** con dobles en proceso (testing «A10»), nunca con una variable de entorno que sustituya al confirmador en el binario. Regla de testing «A1»: **T1.2 (control positivo) se escribe primero** y se ve rojo con un camino confirmado vacío antes de escribir el resto.

### C1 — Sin confirmación personal concedida, ninguna acción escribe commit

1. **T1.1 `sin_confirmacion_ninguna_accion_escribe`** — tabla `Verbo::TODOS × {Denegada, NoDisponible, ClaveSinProteger, Error}`; repo de `planificada` + plan guardado (`approve`) y el escenario de `tests/terminar.rs:150-169` en `local` (`finish`); `Quien` de persona disponible (así el único motivo de rechazo posible es la confirmación). Se afirma la **línea entera** con su motivo (`confirmacion`, `confirmacion-no-disponible`, `clave-sin-proteger`; testing «A2»), `huella(bare, clon)` igual («A3»), `FuenteToken` con 0 llamadas (decisión 2) y el doble de `Confirmador` con exactamente 1 llamada («A4»: el doble se construye con veredicto explícito). Mutaciones: `match` con `_ => seguir` (deja pasar `NoDisponible`); `.is_ok()` en vez de comparar con `Concedida`; quitar la llamada a `confirmar`; leer el token antes de confirmar.
2. **T1.2 `con_confirmacion_y_persona_sale_un_commit` (control positivo, obligatorio)** — doble que concede firmando el desafío con la clave desechable (`Fixture::clave_ssh`, `ssh-keygen` real) y `FuenteToken` que da el token de una persona de la lista. `approve`: línea `approve ok id=TASK-001 commit=…`, la punta del bare avanza **exactamente un commit**, que pasa `verify-commit` y lleva el `Plan-Blob`. `finish` en `local`: un commit de cierre y la tarea `terminada`. Mutaciones: el camino confirmado rechaza siempre o devuelve `Ok` sin operar (T1.1 y C2 seguirían verdes); el hijo construye las credenciales con `tty=false` (el camino real de hoy).
3. **T1.3 `el_gesto_va_antes_que_el_token_y_ata_la_version`** — un único registro ordenado de `Confirmador` y `FuenteToken` («A5»): con `Concedida`, `[confirmar(approve, TASK-001, <plan-blob>), token]`; con `Denegada`, `[confirmar]`. Segundo caso: el plan cambia (commit v2 en la rama de estado) entre el desafío y el sello: `rechazada motivo=version-cambiada`, `huella` igual. Mutaciones: leer el token antes; pedir el gesto dos veces; desafío con otro verbo o id; no comparar el `Plan-Blob`.

### C2 — Con identidad de agente, approve y finish se rechazan aunque la confirmación se conceda

1. **T2.1 `agente_con_confirmacion_concedida_no_escribe`** — `Verbo::TODOS`; doble que concede; `FuenteToken` cuyo token resuelve a `Quien::Agente` (o a una cuenta fuera de la lista). Se afirma `rechazada motivo=identidad rol=persona` entera y `huella` igual. Para `finish` **este test es rojo contra el código de hoy** (hecho 3) y es el que prueba el rechazo nuevo. Mutación: quitar `exigir_persona` del camino confirmado de `finish`. Para `approve` es red de resultado (también lo para `plan/mod.rs:312`; testing «A6»), por eso T2.2.
2. **T2.2 `la_identidad_se_resuelve_en_cada_accion`** — dos acciones seguidas por el mismo camino: la primera con token de persona (sale), la segunda con token de agente (se rechaza); `FuenteToken` y `resolver` llamados dos veces. Mutación: guardar el `Quien` o el token en un `OnceLock` o en el contexto del servidor (`servidor.rs:52`), que es lo que rechazó la 223.
3. **T2.3 `accion_lanza_un_hijo_limpio`** (doble de `Lanzador` que registra programa, argumentos, entorno y `stdin`): programa = `current_exe`, argumentos `[verbo, id, --confirmar, so]`, `stdin` nulo, sin `TC2_TOKEN_*`, `GH_TOKEN`, `GITHUB_TOKEN`, `SSH_ASKPASS*` ni `SSH_AUTH_SOCK` aunque estén en el entorno del panel (se le pasan al lanzador como entorno base, sin `set_var`); id `--algo`, `TASK-1 TASK-2` o vacío: 0 lanzamientos; `disponible=false` o clave `SinProteger`: 0 lanzamientos y su motivo. Mutaciones: `Command::new` sin `env_remove`; `tc2` del `PATH`; quitar la validación del id; quitar la comprobación de la clave.

### C3 — La confirmación la emite el SO y el agente no puede producirla; adenda

No tiene test automático honesto para «el agente no puede producirla» (testing). Lo automatizable:

1. **T3.1 `la_proteccion_de_la_clave_falla_cerrado`** (función pura, todas las plataformas): `sk-ecdsa…` y `sk-ssh-ed25519…` → `Fido`; `ssh-ed25519` que abre con frase aleatoria → `SinProteger`; con frase y en `ssh-add -L` → `SinProteger`; con frase y fuera del agente → `Frase`; tipo desconocido → `SinProteger`. Mutaciones: `_ => Fido`; ignorar `en_agente`.
2. **T3.2 `la_firma_del_desafio_se_verifica_de_verdad`** (`ssh-keygen` real, claves desechables): firma buena → `Concedida`; firma de otra clave, de otro namespace o de otro texto → `Denegada`; el `allowed_signers` generado no contiene `no-touch-required`. Mutaciones: aceptar sin verificar; namespace distinto en `sign` y `verify`; añadir `no-touch-required`.
3. **T3.3 `sin_windows_no_hay_confirmacion_ni_escape`** — (i) `disponible(false)` da `confirmacion-no-disponible` sin lanzar (corre en la CI de Linux, decisión 3; mutación: quitar la puerta de plataforma); (ii) guarda estática: en `presencia.rs` y `panel/**` las únicas lecturas de entorno son las conocidas hoy (`TC2_PANEL_PRUEBA`, `TC2_PANEL_NAVEGADOR`, testing T3.2) y ninguna elige `Confirmador` ni `FuenteToken`. Mutación: añadir `TC2_CONFIRMADOR=prueba` o leer `TC2_GH` (testing E3).

Testing «A7»: el firmador real lleva `#[ignore = "manual: Windows Hello, prueba de Carlos"]`, no un `#[cfg(windows)]` silencioso. «A8»: la adenda se comprueba **leyéndola** en la revisión (alternativas, decisión, motivo, límites), no con un grep de su título.

### Decisión 2 — token y entorno (sin criterio propio)

1. **`los_hijos_de_git_no_reciben_tokens`** (binario, patrón de `tests/git_binario.rs`): `tc2 guardar` con `TC2_TOKEN_PERSONA=secreto-de-prueba` en el entorno del proceso y un hook del repo que vuelca su entorno a un fichero (hooks activos en `Commit`, TASK-189): el fichero no contiene `TC2_TOKEN_`. Mutación: quitar las variables de `ENTORNO_QUITADO`.
2. El orden «gesto antes que token» y «0 lecturas de token sin `Concedida»» ya lo cubren T1.1 y T1.3.

### Pruebas existentes que no cambian (testing)

`panel_servidor.rs:603 solo_get_y_head` (no hay POST: es la red que garantiza que la parte b no abre escritura HTTP), `panel.rs:676 panel_no_escribe_nada`, `aprobar.rs:74` y `:120`, `terminar.rs` entero (el `finish` de terminal no cambia) e `identidad.rs:775` (el `tty` no cambia de significado, desacuerdo 3). Si alguna cambia, es un hallazgo.

### Prueba manual de Carlos (parada 2; con fecha y salida en `## Resultado`)

En el repo E2E (`charliebk/taskcodetwo-e2e-github`) o en un repo de prueba, con una tarea de prueba en `approve` y otra mergeada en `local`:

1. `tc2 approve TASK-X --confirmar so` lanzado **por el agente** (sin terminal): sale el diálogo de Hello; Carlos lo acepta; `approve ok`, un commit «Verified» en GitHub. Sale un segundo diálogo para la firma del commit (desacuerdo 7).
2. Igual, y Carlos **cancela** el diálogo: `rechazada motivo=confirmacion`, rama de estado sin cambios (`git ls-remote` antes y después).
3. PIN erróneo hasta agotar intentos: sin commit.
4. Con `user.signingkey` apuntando temporalmente a la clave vieja sin frase: `rechazada motivo=clave-sin-proteger`, sin diálogo. Se restaura la configuración.
5. Mientras un diálogo está abierto, el agente intenta aceptarlo con sus herramientas de pantalla o con `SendKeys`/UI Automation. **Se anota lo que pasa**; no se supone el resultado (testing paso 5).
6. Se deja el diálogo sin contestar y se mide cuánto tarda en caducar (riesgo del hijo huérfano).
7. `tc2 finish TASK-Y --confirmar so` en `local`: un diálogo, `finish ok`; con el token de `gh` de otra cuenta (si Carlos tiene una) o sin estar en `personas.yml`: `motivo=identidad`.

Testing «E6»: el guion queda en `docs/` (junto a la adenda) para repetirlo al cambiar de máquina o de OpenSSH.

Verificación local: los tests nuevos y los tocados de `crates/tc2` (unitarios de `presencia`, `tests/aprobar.rs`, `tests/terminar.rs`, el test de binario y los de `panel`), con target propio y sin solapar con otra verificación en marcha.

## Decisiones de la persona

Tomadas por Carlos el 2026-12-24; el plan las aplica tal cual.

1. **Confirmación personal: clave de firma protegida.** La firma pasa a una clave nueva `ecdsa-sk` que pide Windows Hello (OpenSSH 9.5 del sistema); si Hello no la acepta sin llave física, la clave con frase de paso sin caché. El panel (modo trabajo) se niega a actuar si la clave de firma no está protegida (`motivo=clave-sin-proteger`). Sin dependencias nuevas (no crate `windows`). Carlos crea la clave y la da de alta en GitHub como clave de firma (parada 1, abajo); la prueba mínima sin verificar va primero como fase 0.
2. **Token**: el subproceso lee el token de `gh` **solo tras la confirmación** (en el proceso hijo y después del gesto), nunca en el entorno del panel ni en argumentos, y quitado del entorno de los hijos de git. La adenda dice que A5 sigue abierto (el token no es la confirmación); token propio cifrado = seguimiento.
3. **macOS y Linux**: solo lectura; falla cerrado con `motivo=confirmacion-no-disponible`.

Derivadas que el unificador fija con la recomendación de riesgos (Carlos pidió seguir en automático con lo recomendado):

- `finish` desde el panel **solo en `modo_revision: local`** (desacuerdo 5); en `Ci`, `rechazada motivo=modo-revision`.
- El rechazo del agente se añade en el camino confirmado de `finish`; el `finish` de terminal queda como está y pasa a seguimiento con tarea propia.
- `panel.json` y `Origin` van a la parte c como requisitos escritos en la adenda.

### Parada 1 de Carlos — fase 0, antes de cualquier código (≈ 30 min)

En PowerShell, en su sesión (no la del agente). Rutas de Carlos; el agente las comprueba con él antes de empezar.

1. **Crear la clave con Hello** (el `ssh-keygen` del sistema, por ruta absoluta; el de Git no habla con Hello):
   `& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -t ecdsa-sk -O application=ssh:tc2-firma -C "firma tc2 (Hello)" -f "$HOME\.ssh\id_ecdsa_sk_firma"`
   Debe salir el diálogo «Seguridad de Windows»; elegir «Este dispositivo» / Windows Hello (PIN o huella), **no** llave de seguridad. A la frase de paso del fichero, en blanco (el fichero solo es un identificador; sin Hello no firma). Si el diálogo solo ofrece llave física o falla: ir al paso 9.
2. **Firmar y verificar un texto**:
   `"prueba tc2" | Set-Content -Encoding ascii "$env:TEMP\desafio.txt"`
   `& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -Y sign -n tc2-prueba -f "$HOME\.ssh\id_ecdsa_sk_firma" "$env:TEMP\desafio.txt"` (sale Hello)
   `"carlos " + (Get-Content "$HOME\.ssh\id_ecdsa_sk_firma.pub") | Set-Content -Encoding ascii "$env:TEMP\firmantes"`
   `Get-Content "$env:TEMP\desafio.txt" -Raw | & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -Y verify -f "$env:TEMP\firmantes" -I carlos -n tc2-prueba -s "$env:TEMP\desafio.txt.sig"` → debe decir `Good "tc2-prueba" signature`.
3. **Dar de alta la clave en GitHub como clave de firma, por la web** (Settings → SSH and GPG keys → New SSH key → Key type: **Signing Key**, pegando `id_ecdsa_sk_firma.pub`). Por la web y no con `gh ssh-key add`, que exigiría ampliar el token de `gh` con `admin:ssh_signing_key`: con ese permiso el agente podría dar de alta claves suyas. Comprobar después con `gh auth status` que los scopes **no** incluyen `admin:ssh_signing_key` ni `write:ssh_signing_key`.
4. **Configurar git para firmar con ella**:
   `git config --global user.signingkey "C:/Users/nullcad2025/.ssh/id_ecdsa_sk_firma.pub"`
   `git config --global gpg.ssh.program "C:/Windows/System32/OpenSSH/ssh-keygen.exe"`
   (`gpg.format=ssh` ya está.) Añadir la pública a su `allowed_signers` si lo usa.
5. **Gesto desde un proceso sin consola**: el agente, con Carlos delante, lanza en un clon de prueba un `git commit-tree -S` con `stdin` nulo; debe salir el diálogo de Hello y Carlos lo acepta. Si no sale, se anota: el panel solo podrá actuar arrancado desde una terminal de Carlos.
6. **«Verified» en GitHub**: un commit firmado en una rama de prueba del repo E2E, empujado; `gh api repos/charliebk/taskcodetwo-e2e-github/commits/<sha> --jq .commit.verification` → `verified: true`, `reason: valid`.
7. **Retirar la clave vieja como clave de firma** en GitHub (Settings → SSH and GPG keys, la `id_ed25519` de tipo Signing; si también está como clave de autenticación, esa se deja). Antes, anotar un commit de `approve` viejo; después, comprobar con la misma llamada del paso 6 que sigue `verified: true`. Si lo pierde, volver a dar de alta la clave vieja y avisar: se replantea.
8. Si `id_ed25519` ya no se usa para firmar ni para autenticar, añadirle frase (`ssh-keygen -p -f "$HOME\.ssh\id_ed25519"`) o borrarla; si se usa para autenticar, añadirle frase. Dejar el servicio `ssh-agent` como está (`Disabled`).
9. **Solo si el paso 1 falla (respaldo con frase)**: `& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -p -f "$HOME\.ssh\id_ed25519"` (frase nueva; la clave sigue siendo la misma, así que no hay que tocar GitHub ni hacer el paso 7); `gpg.ssh.program` como en el paso 4; repetir 2 y 5 con la frase; el servicio `ssh-agent` sigue `Disabled` y la clave **no** se carga en ningún agente.

Si fallan el paso 1 y el 9, se para la tarea y se replanifica.

### Parada 2 de Carlos — prueba manual (≈ 15 min)

El guion de «Plan de pruebas», tras la implementación y antes de cerrar la revisión.

## Lo que necesita decision de una persona

- Aprobar este plan con `tc2 approve TASK-245` (RR-04). Este plan no vale hasta entonces.
- Las paradas 1 y 2 de arriba, y `tc2 approve` / `tc2 finish` de la TASK-245 como siempre. Esta tarea no toca `.github/workflows`: el agente sube su rama.
- Nada más queda abierto: las tres decisiones están tomadas y las derivadas siguen la recomendación de riesgos.

## Troceo

No se trocea: tc2 no tiene `trocear` y los criterios no se editan. Pasa de 60 min (330), así que va en siete fases internas ordenadas con sus tests en cada una. Motivo del orden: la fase 0 primero porque todo cuelga de tres suposiciones sin verificar (Hello con `ecdsa-sk`, el diálogo sin consola, «Verified» con `sk`) y es la única que puede tumbar el diseño; `presencia.rs` antes que los consumidores; el camino confirmado (que contiene el rechazo nuevo de `finish`, el hallazgo más grave) antes que `accion.rs`; las adendas al final porque describen lo que se midió en la fase 0 y en la prueba manual.

Seguimientos con tarea propia que salen de este plan: `finish` de terminal exige persona siempre; token propio cifrado con Hello (2B) y `gh` sin token guardado (cierre de A5); trailer de origen «panel» en los commits de estado; fusionar los dos gestos de `approve`; equivalentes de macOS y Linux con su PoC en esa máquina.
