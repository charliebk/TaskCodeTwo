# Brainstorm — TASK-209, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: aacc5ca92d3e1bdfc

## Enfoque

Un solo dato decide el modo de revision, `revision::modo(cfg, base)`, que devuelve `Ci{origen}` o `Local`. `Local` solo sale sin `plataforma.revisor_id` y sin `.github/workflows/revision-ia.yml` en `origin/develop`; si falta el id pero hay workflow, sigue `sin-revisor` como hoy. Lo consultan `review`, `auto` y `finish`, sin que ninguno vuelva a filtrar `revisor_id` por su cuenta.
En modo `Local`, `review --informe <dir>` guarda la salida de `hallazgos veredicto` con el mismo `GuardarRevision` y en la misma ruta: `Terminar::aplicar` e `informes_de_ultima_ronda` no cambian. `finish` comprueba si la rama ya esta mergeada antes de pedir el modelo de puertas.
Duracion estimada: 330 min, unos 13 ficheros (la 069a estimo 160 y tardo 358). Pasa de 60 min: troceo en «Orden de construccion».

## Piezas y limites

- `revision::modo` (nueva): hoy se filtra `revisor_id != 0` en `revision/mod.rs:175`, `:350-351` y `plataforma/puertas.rs:306`; se unifican los dos de `revision`; `puertas::origenes` sigue siendo el de las puertas. Pura; lo unico nuevo que lee es un `git cat-file` local.
- Parseo del check a `RevisionPublicada`: se extrae de `plataforma/github.rs:951-969` a una funcion pura de `hallazgos`, que llaman el adaptador y la lectura de `check.json` + `anotaciones-k.json` de `hallazgos veredicto` (`hallazgos/orden.rs:350-404`). Sin segundo validador.
- `revision::guardar_informe` (`revision/mod.rs:478-517`) se extiende: recibe una `RevisionPublicada` ya leida, del PR o del directorio local; `Dictamen::de_titulo`, `ronda_de_titulo` e `InformeTarea::nuevo` en un unico sitio. El `sha` local es el head empujado de la rama; si no casa, rechazo.
- `auto::tras_review` (`auto/mod.rs:394-414`) se extiende: en modo `Local`, sin informe, delega la revision local en vez de `Detener` (variante nueva de `Delegado`, `auto/fase.rs:13`); con informe, `local` se trata como `ok`/`fallo`, y las puertas de `carril::accion` no cambian.
- `terminar::integrar` (`terminar/mod.rs:180-198`) se extiende, no `integrar_pr` (compartido con `release`; su contrato «puertas-sin-origen antes de conectar» se mantiene): primero `es_ancestro(origin/rama, origin/base)` y, si ya esta mergeada, `Ok(None)` sin conectar; en modo `Local` con el PR abierto, `esperando` con `pr=` y «mergea tu el PR», nunca `puertas-sin-origen`.
- Motivo de la Regla 4D: se extiende en `terminar/mod.rs:110-122` (donde se pone `arreglo=`); `Terminar::aplicar` sigue sin saber de configuracion. En `Local`, `arreglo` manda a la revision local y a `docs/ci/revision-ia.md`; en `Ci`, a `tc2 review`. El caso de TASK-206 en `Ci` necesita leer el check por `sha` del PR cerrado: amplia el puerto `Plataforma`.

## Orden de construccion

1. Parte a (110 min): `revision::modo`, extraccion del parseo a `hallazgos` y `review --informe` por `GuardarRevision`.
2. Parte b (50 min): `tras_review` y la variante de `Delegado`, con la skill `auto` al dia.
3. Parte c (70 min): `finish` con la rama ya mergeada antes del modelo de puertas, el `esperando` del modo `Local` y los dos `arreglo`.
4. Parte d (60 min): TASK-206 en `Ci`: finish lee `revision-ia` por `sha` del PR mergeado y lo guarda; adenda al puerto de F1-4/F1-13.
5. Parte e (40 min): `docs/guia.md`, `docs/guia.en.md` y el test de `referencia.rs` (los textos i18n van con cada parte).

## Alternativa descartada

- Clave explicita (`revision: local`): anade una clave a un esquema cerrado (F2-7) y una segunda fuente de verdad junto a `revisor_id`.
- Que la puerta de `finish` la decida `Terminar::aplicar` con la configuracion: romperia la pureza de la operacion de estado.

## Desacuerdos previstos

- Riesgos: deducir `Local` sin marca explicita; con dos senales juntas (sin `revisor_id` y sin workflow) basta.
- Dominio: en `Local`, `finish` no mergea nunca; mergea la persona (F1-10).
- Riesgos y dominio: la parte d amplia la lista cerrada del puerto (F1-4); si no se acepta, sale de la tarea y el caso de TASK-206 en `Ci` queda en un mensaje claro.

## Suposiciones no verificadas

- Que paso exactamente en TASK-206 (no se pudo leer el commit).
- Que los `.md` locales pasen `regla_4d_completa` (mirar `resumen_veredicto`).
- Si el numero del PR mergeado se sabe sin API nueva.
- Si el informe necesita un campo `origen: ci|local`.
- Que GitLab no tenga su propio `leer_revision`.
