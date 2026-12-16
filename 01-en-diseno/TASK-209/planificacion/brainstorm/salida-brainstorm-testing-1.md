# Brainstorm — TASK-209, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: a20df500a5a47b011

## Comprobabilidad del enfoque

Se puede demostrar desde fuera: rama de estado del bare (`revision-ia-<sha12>.json`, `estado_en`), `motivo=`/`arreglo=` del informe y peticiones al doble (`Nada` hace panic). El doble no demuestra leer el check de un PR ya mergeado (caso TASK-206).

## Pruebas que hacen falta

- review sin `revisor_id`, con informe de `hallazgos validar/veredicto` (fixtures de `tests/fixtures/hallazgos`), deja `TASK-001/revision/revision-ia-<sha12>.json` en el bare y `auto` no acaba en `sin-revisor` — fixture git real + `Ci` de `tests/auto.rs` — roja si se repone `("sin-revisor", _) => Detener` (`auto/mod.rs:402`) o el atajo de `revision/mod.rs:174-179`.
- La misma review con respuesta en prosa o un hallazgo sin evidencia sale rechazada y deja intacta la rama de estado — git real — roja si se guarda sin pasar por `validar`.
- finish sin `revisor_id` (y variante sin clave `plataforma`), rama ya mergeada en `origin/develop` por otro clon e informe local: `ok`, `terminada`, sin `puertas-sin-origen` y con `Nada` — roja si el ancestro vuelve a ir detras de `modelo_de_base` (`terminar/mod.rs:274-288`).
- TASK-206: PR mergeado por la persona, sin informe guardado; finish lee `revision-ia` del PR mergeado, lo guarda con `GuardarRevision` y cierra — `Apuntes` ampliado con PR mergeados y `leer_revision` — roja si se quita esa lectura.
- `regla-4d-sin-informe` con dos fixtures que solo cambian la config: con revisor `arreglo=tc2 review TASK-001`; sin revisor, a la revision local y a `docs/ci/revision-ia.md` — roja si se juntan las dos ramas del `if` de `ciclo/operacion.rs:330`. Se asevera `motivo`/`arreglo`, no la prosa.
- E2E `#[ignore]` en `plataforma_e2e.rs`: PR mergeado a mano en el repo de pruebas y lectura del check `revision-ia` de ese PR con el adaptador real (`TC2_E2E_*`) — roja si busca solo PR abiertos o lee el check del merge commit en vez del head.

## Lo que se rompe de lo existente

- `terminar.rs::finish_sin_pr_ni_merge_o_sin_origen_rechaza_sin_escribir` (segunda mitad): deja de esperar `puertas-sin-origen` sin revisor; la nueva expectativa debe seguir sin escribir.
- `auto.rs::sin_revisor_para` y el unitario de `auto/mod.rs:567`: se renombran, no se borran; el invariante «sin-revisor nunca es verde» se queda.
- `revision.rs::review_empuja_abre_el_pr_y_pasa_a_en_revision`: compara la linea entera con `revision-ia=sin-revisor`; solo se cambia a proposito y se dice en la tarea.
- `referencia.rs::guias_dicen_lo_que_exige_a_la_persona` (G3): se anade el modo sin puertas y se quitan «un merge a mano lo deja sin cerrar» (`guia.md:86`, `guia.en.md:86`).

## No cubierto a proposito

- Que el informe local refleje una revision de verdad: `validar` solo comprueba la forma; riesgo del proceso.
- Ciclo completo en un repo privado gratuito sin rulesets: lo hace el piloto de la 069b.
- MR mergeado a mano en GitLab: solo si la tarea anade una operacion nueva al puerto; si la anade, deja de ser opcional.

## Coste de mantenimiento

Dos caminos de cierre y dos fuentes del informe que confluyen en `GuardarRevision`: si el JSON local se aparta del de CI, `metricas` e `informes_de_ultima_ronda` tendran que leer dos formatos. Cada operacion nueva del puerto obliga a tocar `Parcial`, `Doble`, `Apuntes`, `Ci` y los dos adaptadores.

## Desacuerdos previstos

- Con arquitectura: si «sin puertas» se deduce solo de la ausencia de `revisor_id`, una config incompleta y el modo elegido no se distinguen en ninguna prueba; hace falta una senal explicita que la fixture pueda poner y quitar.
- Con arquitectura y riesgos: la lectura del check del PR mergeado no vale solo con el doble; hace falta el E2E ignorado.

## Suposiciones no verificadas

- No se leyo TASK-206 (sin Bash).
- Como recibe `review` el informe local.
- Si `finish` comprueba que el `sha12` del informe es la cabeza mergeada (hoy solo mira la ronda mas alta, `operacion.rs:329`).
- Si «sin workflow de revision IA» se decide por config o mirando `.github/workflows/revision-ia.yml`.
- Ficheros: `crates/tc2/tests/{terminar,auto,revision,referencia,plataforma_e2e}.rs`, `crates/tc2/tests/comun/{plataforma,terminar}.rs`.
