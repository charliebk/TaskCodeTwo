# Informe de revision — TASK-190 (ronda 1)

- Commit revisado: 3d8bdd748fa219587c7a5e5ee8795f17e967b19d
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/verificar.rs:956-958 (`una_confianza_antigua_con_cierre_vacio_ya_no_vale`) | implementacion |
| MEN-1 | MENOR | corregido | docs/ci/verificacion-reutilizable.md:451-462 y 576-580 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/i18n/catalogo/verificacion.rs:37-40 (`CIERRE_VACIO`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Alcance: pase generico completo (el diff solo cae en Rust, pero la peticion me asigna calidad,
tests y documentacion). Suite: solo he corrido en un clon propio (`...\pruebas-claude\taskcodetwo\task-190-rev-cal`,
ya borrado) los 4 tests nuevos (`un_fichero_ejecutado_por_nombre_y_cambiado_no_se_ejecuta`,
`una_orden_sin_ficheros_no_se_confia_salvo_con_confianza_incluye`, `una_confianza_antigua_con_cierre_vacio_ya_no_vale`,
`un_binario_nombrado_por_la_orden_se_hashea`): 4/4 en verde en Windows. No he repetido la suite entera.

### IMP-1 — el test de la entrada antigua reescribe a mano la formula de la huella y pasa igual si esa formula esta mal (disfraz latente + duplicacion)

El test construye la entrada "antigua" con
`sha256("orden\0{shell}\n{orden}\0incluye\0\0")` copiada de `cierre::huella`. Si la formula del
test no coincide con la real, `estado` da `Cambiado` por la rama ya existente (`e.huella != c.huella`)
y el test pasa **sin que la regla nueva de `estado` haga nada**.

Reproduccion (clon propio, rama de la tarea):

1. Mutar la regla nueva (quitar `Some(_) if c.cierre.ficheros.is_empty() => Estado::Cambiado,`):
   `una_confianza_antigua_con_cierre_vacio_ya_no_vale` pasa a rojo (`codigo Some(0)` en vez de `Some(3)`).
   Es decir, hoy si discrimina.
2. Estropear la formula del test (`incluye\0\0` -> `incluye\0X\0`) con la regla nueva intacta:
   el test sigue **verde**. Ninguna asercion distingue "huella igual con cierre vacio" de "huella distinta".

Incoherencia concreta: el dia que `cierre::huella` cambie de formato (una version nueva de la huella,
un separador), el test seguira verde y dejara de proteger la regla de `estado`, sin que nadie se entere.
Es la misma decision (como se compone la huella de un cierre vacio) escrita dos veces.
Arreglo: derivar la huella con la funcion real (exponerla a los tests) o, sin tocar el codigo, anadir al
test un control positivo previo: con la misma entrada pero con un fichero en `ficheros` y la huella
completa, `verificar` da `confiado`, para probar que la huella escrita a mano es la que `estado` compara.

### MEN-1 — documentacion de la confianza desactualizada tras el cambio

`docs/referencia.md` no habla de la confianza (su `confiar` sale del catalogo; sin cambios necesarios),
pero la doc viva del comportamiento si, y no recoge N1:

- `docs/ci/verificacion-reutilizable.md:454-457` describe el cierre como "los scripts versionados que nombra
  y, a su vez, los que nombran estos"; ahora, para la orden, entra **todo fichero versionado que nombra**
  (p. ej. `tools\check.exe`), y la tabla de estados (459-463) no menciona que `tc2 confiar` rechaza con
  `motivo=cierre-vacio` ni que una entrada antigua con cierre vacio pasa a `cambiado`.
- `docs/ci/verificacion-reutilizable.md:576-580` ("Limites") dice que lo que se carga por modulo "se declara
  en `confianza_incluye`", pero no que ahora es **obligatorio** para `python -m x`, `cargo xtask`, `npm test`
  (sin eso no se puede confiar). Es el cambio de comportamiento mas visible para quien ya usaba tc2.
- ADR F1-8 decision 5 (lineas 437-443 y 452-462) y su PoC A2 ("sin orden o cierre vacio=0") son historicos y
  siguen siendo ciertos como registro; no se tocan, pero conviene una nota de enmienda que apunte a TASK-190
  (la decision ya no admite la huella "solo del texto de la orden").

Verificado con busqueda de `confianza_incluye`, `confiar` y `cierre vac` en `docs/`: no hay mencion de
`cierre-vacio` ni de `CIERRE_VACIO` fuera del codigo y los tests.

### MEN-2 — `CIERRE_VACIO` se equivoca cuando `confianza_incluye` ya esta declarado pero no casa con nada

Mensaje: "no nombra ningun fichero versionado ... declara en confianza_incluye ...". Es cierto y dice que hacer
en el caso normal (comprobado: `confiar rechazada motivo=cierre-vacio`, salida 3, con el texto y la ruta
`.taskcode/config.yml`; el ejemplo `«xtask/**» y «Cargo.lock»` es valido segun las reglas de globs).

Pero con `comando: 'python -m chequeo'` y `confianza_incluye: ['noexiste/**']` el resultado es el mismo mensaje
(manda a "declarar" lo que ya esta declarado) y **no** sale el aviso `globs-sin-ficheros` que la doc (l. 573-574)
promete en `tc2 confiar`, que seria justo la pista util (el glob no casa nada). Reproducido con el binario del clon.
Arreglo: si hay globs declarados, que el mensaje (o el informe) diga que ninguno casa con ficheros versionados.

### Notas sin hallazgo

- SEG-10 reproduce el caso estructural de la auditoria (orden que ejecuta un fichero por nombre sin forma de
  ruta: `sh chequeo`; en Windows `.\chequeo` -> `chequeo.bat` por PATHEXT), no el literal `python -m chequeo`;
  es un sustituto razonable y portable. Su asercion que discrimina contra `develop` es la primera
  (`motivo=cierre-vacio`); el tramo "confianza_incluye declarado -> PR cambia el fichero -> cambiado" es el control
  que ya pasaba antes. Lo dice bien el invariante del caso. Se verifica ademas el control positivo (la base confiada
  se ejecuta) y que el PR no deja testigo.
- `un_binario_nombrado_por_la_orden_se_hashea` (criterio 3) y la parte de `confiar` del criterio 1 tienen aserciones
  fuertes (`ficheros=1`, `confianza=cambiado`, `!se_ejecuto`); el criterio 3 cubre el cambio de `Indice::versionado`.
- El plan preveia un test unitario en `confianza/mod.rs`; se cubre por integracion (aceptable).
- Tras el cambio, una entrada antigua pasa a `cambiado` y `verificar` dice "no esta confiada ... ejecuta `tc2 confiar`",
  que ahora responde con `cierre-vacio`: dos saltos, pero el segundo mensaje es accionable.

## Regla 4D

- Duplicacion: IMP-1 (formula de la huella copiada en el test).
- Desviacion: cumple (el diff se queda en confianza/cierre, mensaje, SEG-10 y tests; el movimiento de carpetas de tareas es del ciclo).
- Diluvio: cumple (un `Indice::versionado` de 4 lineas junto a `script`, una rama en `estado` y otra en `confiar`).
- Disfraz: IMP-1 (el test pasa igual con una huella mal escrita).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/confianza/{mod.rs,cierre.rs}`, `crates/tc2/src/i18n/catalogo/verificacion.rs`, `crates/tc2/tests/{verificar,seguridad}.rs`: necesarios para mutar y reproducir.
- `docs/ci/verificacion-reutilizable.md`, `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`, `docs/referencia.md`, `docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md`: la peticion de la persona pedia comprobar la documentacion de la confianza.
