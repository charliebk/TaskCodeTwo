> Nota (TASK-249, parte b de TASK-247): salida reutilizada del brainstorm de la TASK-247, ya troceada. Solo aplica lo de los criterios C2 y C3 (aviso del hook y adenda F1-8); C1 ya esta hecho en la TASK-248.

## Enfoque propuesto, con rutas y nombres concretos
- Precedente: `approve`. `lib.rs:749-773` (`transicion`) resuelve quien lanza la orden con `identidad::resolver`; `plan/aprobar.rs:71-74` solo acepta `Quien::Persona`; `identidad.rs:292-333` (`quien_ejecuta`) da `Persona` solo con TTY y `TC2_TOKEN_PERSONA` verificado contra la API y `personas.yml`, y sin TTY da `Quien::Agente`. `confiar` reutiliza esa resolucion; ningun mecanismo nuevo.
- La puerta va en la raiz de composicion (`lib.rs:378-384`, rama `confianza::NOMBRE`), no dentro de `confianza`: `lib.rs` monta el cierre con `identidad::resolver` y se lo pasa a `confianza::orden`, que lo llama tras validar argumentos y clave (`mod.rs:346-360`) y antes de `confiar_en` (`mod.rs:361`). Un error de uso no gasta red y nada lee ni escribe el almacen sin persona.
- Forma: `pub fn orden(args: &[String], persona: impl FnOnce() -> Result<(), Informe>) -> Informe`; `confianza` sigue sin conocer `identidad` ni `plataforma`.
- Rechazo con el contrato de `approve`: `confiar rechazada motivo=identidad rol=persona` (codigo 4), con las claves del rechazo de identidad (`cache=`, `cuenta=`), como `plan/mod.rs:306-317`.
- Hook: `como_hook` (`verificacion/ejecutar.rs:342-375`) ya sale con 0 y escribe en stderr `HOOK_NO_SE_EJECUTA` con el diagnostico `CAMBIADA` (`ejecutar.rs:240-251`) (leido, no ejecutado). Falta: el texto distingue mal `cambiado` de `nunca`, y `CAMBIADA`/`NUNCA_CONFIADA` (`i18n/catalogo/verificacion.rs:65-72`) dicen al lector (con `--hook`, el agente) «ejecuta `tc2 confiar`». Se propone `HOOK_CAMBIADA` propio que diga que hay que pedirselo a la persona en su terminal.
- ADR: adenda «(TASK-247) quien puede volver a confiar» en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`, que cierra el pendiente de la adenda TASK-197 (1015-1016) y cita el residuo `A5` (553-556): con el mismo usuario del sistema el agente puede sacar el token del llavero; la puerta sube el liston pero no cierra `A5`.
- Vigilante: `vigilante.ps1:27` pone `TC2_TOKEN_PERSONA=(gh auth token)` y 45-48 lanzan `tc2 confiar` desde su consola; `approve ok` en el log prueba la via `resolver` con TTY. Con la misma puerta, `confiar` sigue funcionando ahi. Ninguna variable de escape.

## Que se extiende y que se crea
- Se extiende `confianza::orden` (parametro de la puerta). `confianza::confiar` (`mod.rs:218`) queda sin puerta: primitiva de biblioteca.
- Se extiende `lib.rs` en la rama de `confiar`: `identidad::Entorno` como `transicion` (TTY de stdin y `plataforma::de_entorno()`).
- Se crea en `identidad.rs` `exigir_persona(e: Entorno, op) -> Paso<()>` que convierte `Quien::Agente` en `motivo=identidad rol=persona`. Regla 4D: esa linea ya se construye en `plan/mod.rs:306` (`sin_persona`), `plataforma/conexion.rs:236` (`exigir_persona`) y `plataforma/credenciales.rs:274` (`rol_no_valido`); unificar `approve` queda como seguimiento.
- Catalogo: `CONFIAR_SIN_PERSONA` (como `APROBAR_SIN_PERSONA`, `i18n/catalogo/plan.rs:94`) y `HOOK_CAMBIADA`; se reescriben `CAMBIADA` y `NUNCA_CONFIADA`.
- Docs: `docs/ci/verificacion-reutilizable.md` (linea 522) y la entrada de `confiar` en `docs/referencia.md` y `.en.md`.

## Limites que cruza
- `lib.rs` depende de `identidad` y `confianza`; `confianza` no depende de `identidad`; `verificar` no cambia.
- Contrato de `tc2 confiar`: resultado nuevo `rechazada motivo=identidad rol=persona`; la linea `ok`, el almacen, `VERSION_ALMACEN` y la huella no cambian.
- Coste: `confiar` con TTY pasa a necesitar red (`resolver_con` trae la base, `identidad.rs:649-656`, y hace `GET /user`), como `approve`; sin TTY rechaza sin red.
- `verificar --hook`: mismo codigo (0) y misma linea de contrato; solo cambia el texto de stderr.
- Arnes: `tests/comun/verificacion.rs:189-192` confia lanzando el binario sin TTY; la costura correcta es llamar a `tc2::confianza::confiar` directamente, nunca una variable de entorno que salte la puerta.

## Alternativas descartadas
- Comprobar solo que `TC2_TOKEN_PERSONA` esta en el entorno (como `lote::con_credencial_de_persona`, `lote/mod.rs:242-248`): no verifica que sea una persona de la lista.
- Meter la puerta dentro de `confianza`: dependencia de un modulo bajo hacia `identidad` y `plataforma`, y red en la unidad del hook.
- `exit 2` en el hook con `cambiado`: incumple «sin bloquear» y empuja al agente en bucle.

## Desacuerdos previstos
- Con riesgos, la red en `confiar`: aceptarla como en `approve`.
- Si piden una puerta mas fuerte contra `A5` (firma): fuera de la tarea; la adenda nombra `A5` como residuo.

## Suposiciones no verificadas
- Que Claude Code no muestra el stderr de un hook `Stop` con salida 0 fuera del modo detallado (si es asi, «visible» pediria un `systemMessage` en stdout; consultar la documentacion de hooks).
- Que «sin bloquear el commit» se refiere al hook `Stop` (no hay `pre-commit` que lance `verificar`).
- Que ningun skill o plugin manda al agente lanzar `tc2 confiar`.

## La decision de diseno que mas me preocupa
La puerta se apoya en el TTY de stdin: cualquier lanzador con consola real (como el vigilante) es «persona». La adenda debe decirlo: impide que el agente confie por reflejo, no que alguien con el token y una consola lo haga.
