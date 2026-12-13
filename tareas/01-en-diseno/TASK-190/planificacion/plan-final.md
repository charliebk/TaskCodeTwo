# Plan — TASK-190: Confianza de verificar con cierre vacio: fallar cerrado (F9-6 N1)

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado y del arreglo minimo
de N1 en docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md.)

## Enfoque propuesto

Duracion estimada: 60 min (de la rama abierta al cierre con merge; senales: 2 ficheros de codigo previstos, confianza/cierre.rs y confianza/mod.rs, 1 capa, 3 criterios)

Hoy el cierre de una orden solo recoge scripts versionados que la orden nombra
como ruta (`cierre.rs`, `Indice::script` filtra por `SCRIPT`, y `candidatos`
solo toma tokens con `.` o `/`). Por eso `python -m chequeo`, `cargo xtask
verificar` o `npm test` dan `ficheros=0`, y `tc2 confiar` los acepta: la
huella solo cubre el texto de la orden y cualquier cambio de codigo sigue
`confiado`.

1. **Fallar cerrado en `confiar`** (`confianza/mod.rs`, `confiar` u `orden`):
   si el cierre sale vacio, `rechazada motivo=cierre-vacio` con un mensaje
   (i18n, catalogo de verificacion) que dice que declare en
   `confianza_incluye` los ficheros que ejecuta la orden (ejemplos `cargo`,
   `python -m`, `npm`). No se escribe nada en el almacen. Con
   `confianza_incluye` que si casa con ficheros, el cierre no sale vacio y
   `confiar` sigue como hoy.
2. **Fallar cerrado en `estado`** (lo que usan `verificar` y el hook `Stop`):
   una entrada guardada por una version anterior con cierre vacio deja de
   dar `Confiado`; da `Cambiado` (la huella guardada ya no se acepta), con lo
   que `verificar` no ejecuta y pide `tc2 confiar`, que ahora la rechaza
   hasta declarar `confianza_incluye`. Asi una maquina ya expuesta tambien
   queda cerrada, sin migracion del almacen.
3. **Hashear todo fichero versionado nombrado por la orden** (`cierre.rs`):
   los candidatos de la propia orden entran si son ficheros versionados,
   sea cual sea su extension (`tools/check.exe`); el escaneo de rutas dentro
   de un fichero sigue limitado a scripts (`es_script`) y a `MAX_ESCANEO`,
   como hoy. Lo que nombran los scripts por dentro sigue pidiendo extension
   de script (no se amplia: seria otro cambio de alcance).
4. Documentacion: la ayuda de `confiar` y la referencia generada salen del
   catalogo; se anade en el mensaje nuevo, sin otra doc a mano.

## Reutilizacion (Regla 4D)

- `cierre::calcular`, `Indice`, `candidatos` y `huella`: se reutilizan; solo
  cambia el filtro de los candidatos de la orden (nuevo `Indice::versionado`
  junto a `Indice::script`, mismo mapa `rutas`).
- `Calculo`, `confiar`, `estado` y `error_de_cierre` de `confianza/mod.rs`:
  la regla del cierre vacio va en `Calculo`/`confiar`/`estado`, sin otra
  capa.
- `Informe::nuevo(..., Resultado::Rechazada).con("motivo", ...)` y el
  catalogo i18n de verificacion, como `glob-invalido`.
- Tests: el fixture de `crates/tc2/tests/verificar.rs` (configs con
  `comando`, `c.tc2(&c.repo, &["confiar", CLAVE])`) y el catalogo
  `tests/fixtures/inyeccion/casos.json` con `comun::catalogo`
  (`comprobar_catalogo`) para el caso SEG de N1 en `tests/seguridad.rs`.
- Nuevo: solo el motivo `cierre-vacio` y su mensaje; no hay helper parecido.

## Riesgos aceptados y que los contiene

- **Rompe a quien hoy confia en `cargo ...`/`npm ...` sin
  `confianza_incluye`**: es el objetivo (fallar cerrado). Lo contiene el
  mensaje con el arreglo y que `estado` diga `cambiado`, no un error opaco.
  Los tests existentes que confian ordenes sin cierre se ajustan declarando
  `confianza_incluye` o un script, sin relajar lo que comprueban.
- **Un `confianza_incluye` demasiado estrecho** (declara un fichero y la orden
  ejecuta otros): queda fuera; la auditoria propone un valor por defecto
  amplio, que seria otra decision de producto (anotado, no hecho).
- **N11** (el almacen por ruta) se atenua al no haber cierres vacios, pero no
  se corrige aqui.

## Plan de pruebas

Tests nuevos por criterio (1 a 3):

- Criterio 1 (2, `tests/verificar.rs`): `confiar` con `comando: python -m
  chequeo` sin `confianza_incluye` da `rechazada motivo=cierre-vacio` y no
  escribe el almacen; con `confianza_incluye: [chequeo.py]` da `ok
  ficheros=1`. Mutacion: quitar la comprobacion del cierre vacio → el primero
  sale `ok`, rojo.
- Criterio 2 (1 + catalogo, `tests/seguridad.rs` y `casos.json`, SEG-10): con
  `confianza_incluye: [chequeo.py]`, confiar, cambiar `chequeo.py` para que
  escriba `PWNED.txt`, `verificar` da `confianza=cambiado` y `PWNED.txt` no
  existe. Mas un test unitario en `confianza/mod.rs`: una entrada guardada
  con cierre vacio da `Cambiado` en `estado`. Mutaciones: devolver
  `Confiado` con cierre vacio → rojo; volver a excluir los no-script → rojo
  en el criterio 3.
- Criterio 3 (1, `tests/verificar.rs`): `comando: tools/check.exe` (fichero
  versionado sin extension de script) da `ficheros=1`, y cambiar sus bytes da
  `confianza=cambiado`. Mutacion: volver a `Indice::script` para la orden →
  `ficheros=0` y rechazo, rojo.

Verificacion: clippy y tests de `verificar`, `seguridad` y `confianza`
antes de `review`; la suite completa la pasa `finish`.

## Lo que necesita decision de una persona

Decidido con la recomendada (cadena automatica aprobada por Carlos el
2026-12-13): fallar cerrado sin valor por defecto para `confianza_incluye`
(la auditoria lo sugiere; elegir un `**` amplio es decision de producto y se
deja como nota en el `## Resultado`).
