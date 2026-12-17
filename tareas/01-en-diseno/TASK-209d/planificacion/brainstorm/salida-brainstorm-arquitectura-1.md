# Brainstorm — TASK-209d, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a4eb13859e2d6edaa

## Enfoque
En `Ci`, el camino «sin PR abierto y la rama ya está en la base» de `integrar_con_puertas` (`crates/tc2/src/terminar/mod.rs:335`) deja de devolver `Ok(None)` a ciegas. Ahora busca el merge con la misma comprobación git de `mergeado_sin_puertas`, localiza el PR mergeado con una operación nueva del puerto y lee su check con el `leer_revision` que ya existe. Si hace falta, lo guarda con el `GuardarRevision` de `review` y entrega el commit a `Terminar::con_merge`, igual que en `Local`.
El puerto solo gana una lectura, la de localizar el PR mergeado. El check, el filtro por App y las anotaciones se siguen leyendo con `leer_revision`, que ya trabaja por número de PR (`GET pulls/{n}`, `github.rs:915`).

## Piezas y limites
- `terminar::merge_de_la_rama(g, principal, rama, base) -> Paso<Result<String, motivo>>`: se crea extrayendo la primera mitad de `mergeado_sin_puertas` (`mod.rs:277-297`: `origin/<rama>`, `es_ancestro`, `merge_con_segundo_padre`). Así `Local` y `Ci` usan la misma comprobación y no aparece una segunda definición de «mergeado a mano».
- Puerto `Plataforma::pr_mergeado(rol, rama, base, head) -> Paso<Option<u64>>`: se crea con `no-soportada` por defecto, como `leer_revision` y `verificacion_de_rama`. Lo que ya existe (`prs_abiertos`) solo ve PR abiertos y `verificacion_de_rama` devuelve el más reciente sin base ni head. Devuelve solo el número: `leer_revision` ya comprueba el head y el origen.
- GitHub: se reutiliza `Endpoint::PrsDeCabeza` (state=all) y el filtro de repo propio de `verificacion_de_rama` (`github.rs:984-986`), sacado a un helper privado para no duplicarlo, y se añade el filtro por `base`, por `head.sha == head` y por PR mergeado. GitLab: `Endpoint::MrsMergeados{rama, base}` nuevo, junto a `MrsAbiertos` (`gitlab.rs:155`).
- Lectura del check: se reutiliza `Plataforma::leer_revision` sin tocarlo. Su resultado vale solo si `RevisionPublicada.sha == head`; el filtro `revision_de_origen` por App y `aceptados_de_check` ya están dentro.
- Guardado: se extiende `revision/mod.rs` subiendo a `pub(crate)` el trío `guardar_informe`/`informe_de`/`guardar` (`mod.rs:645-691`), no se copia en `terminar`. Antes de conectar se mira `guardar::informe_del_commit(head)`: si ya hay informe de origen `Ci` de ese commit, se cierra sin red, y repetir `finish` da el mismo resultado.
- `Terminar`: se extiende cambiando `(Modo::Local, Some(sha))` por `(_, Some(sha))` en `ciclo/operacion.rs:365`. `admitido(Ci, Local)` ya rechaza el informe local, así que en `Ci` solo cuenta el del check del commit mergeado. `Integrado::Commit(sha)` se reutiliza para `Ci`.

## Orden de construccion
1. Extraer `merge_de_la_rama` de `mergeado_sin_puertas` sin cambiar el comportamiento de `Local` (se puede entregar solo).
2. Generalizar la operación `Terminar` a `(_, Some(sha))` y subir a `pub(crate)` el guardado de `revision`.
3. Operación `pr_mergeado` en el puerto: con el valor por defecto y en el doble primero, después GitHub y después GitLab, cada uno con su E2E `#[ignore]`.
4. Conectarlo en `integrar_con_puertas`. La closure `sin_pr` (FnOnce) deja el sha y el PR en una variable local, así `integrar_pr` y `release` quedan intactos. Después `integrar` devuelve `Integrado::Commit`.
5. Adenda en `docs/adr/F1-13-adaptador-de-plataforma.md` (operación `pr-mergeado`), al estilo de la adenda F6-5.

## Alternativa descartada
- Generalizar `leer_revision` a `leer_revision_de_commit(sha)` leyendo `check-runs` por commit sin buscar el PR: `InformeTarea::nuevo` necesita el número de PR (`revision/mod.rs:667`), y además duplicaría la lectura de anotaciones que hoy está en un solo sitio.
- Hacer genérico el retorno de `sin_pr` en `integrar_pr`: obliga a tocar `release`, que no tiene nada que ver con este cambio (desviación). Con la variable capturada en la closure basta.

## Desacuerdos previstos
- Con dominio/riesgos, sobre GitLab: la adenda F6-5 dice que «GitLab no tiene revisión en CI» y `leer_revision` da `no-soportada` allí. Mi posición: en GitLab el puerto localiza el MR mergeado, pero el check no se lee ni se inventa. `finish` sigue entonces por `informes_de_ultima_ronda`, y el E2E de GitLab solo prueba la localización. Si se pide que GitLab cierre leyendo un `revision-ia`, eso es otra pieza (leer la descripción del status) y que lo decida Carlos.
- Con riesgos, sobre la rama borrada tras el merge (sin `origin/<rama>`): mi posición es rechazar igual que en `Local` (`rama-sin-origen`) y no sacar el head de la API, porque eso abriría una segunda fuente de verdad para el commit mergeado.

## Suposiciones no verificadas
- Que `GET pulls/{n}` de un PR ya mergeado da en `head.sha` el último head; así lo documenta la API, pero no lo he probado. Lo confirma el E2E de GitHub.
- Que `GuardarRevision` acepta escribir desde `finish`, con la tarea `en-revision` y el mismo dueño; habría que mirar su `aplicar` en `revision/guardar.rs`.
- Que el `Plataforma` que da `e.conectar` en `finish` lleva el rol `Agente` que usa `guardar_informe`; si no, habría que pasar el rol como parámetro. Está en la construcción de `revision::Entorno`.
- Que la nota MEN-2 sobre `lote::fin` (suelo `Ci{origen:None}`) no cambia, porque esta parte no hace que el lote lea el modo. Habría que confirmarlo en `lote/mod.rs:943`.
- Que no hay que tocar ninguna otra implementación de `Plataforma` (dobles de prueba) además de las de `plataforma/` gracias al valor por defecto; bastaría buscar `impl Plataforma for`.
