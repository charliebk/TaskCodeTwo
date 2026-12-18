# Peticion de revision — TASK-212b (ronda 1)

- Tarea: TASK-212b — plan e historia (120 min) (parte b de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): 16133af5d0e057b51aee7dee7b3a81f74d4ed768
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212b (criterios de aceptacion y plan)
- Alcance: completa (motivo: primera ronda de revision)

## Instrucciones para el agente revisor

Eres un revisor INDEPENDIENTE del agente que implemento. Tu trabajo es
reproducir empiricamente, no leer el diff y opinar: clona el repo a un
directorio temporal, corre la suite tu mismo (salvo que esta
peticion ya traiga la verificacion de la ronda en verde para el commit revisado;
entonces vale ese resultado) y construye el caso que
rompe el codigo antes de reportarlo. Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. Vuelca tu salida en el
informe de esta ronda (informe-revision-1-rust-wasm-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-212b/tarea.md
- tareas/03-en-revision/TASK-212b/planificacion/
- crates/tc2/src/git/estado.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/historia.rs
- crates/tc2/src/migrar/legado.rs
- crates/tc2/tests/actualizar_proyecto.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/convivencia_016.rs

## Commits a revisar (git log develop..HEAD)

````
16133af5 docs(TASK-212b): resultado y autorrevision
ee013c87 test(TASK-212b): bytes del legado por su objeto, sin lanzar git a mano
da54294c docs(TASK-212b): adenda de F1-12 con el legado de ficheros
b139f562 feat(TASK-212b): el plan lista el legado por fichero y el commit 3 lo lleva
159f93e2 feat(TASK-212b): catalogo de ficheros al legado y deteccion de tokens
e16ce91e chore(TASK-212b): tarea en curso
bcf7c875 merge(TASK-212b): develop en feature/task-212-actualizar-conserva-todo-y-demuestra-que para seguir con la parte
````

## Diff de tu dominio (8 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index 1dea7227..0bef35fd 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -344,21 +344,64 @@ fn entradas_de_cambios(
     tmp: &Temporal,
     cambios: &[Cambio],
 ) -> Paso<String> {
+    let contenidos: Vec<&[u8]> = cambios.iter().map(|c| c.contenido.as_bytes()).collect();
+    let shas = escribir_blobs(git, dir, op, tmp, &contenidos)?;
+    let mut entradas = String::new();
+    for (c, sha) in cambios.iter().zip(&shas) {
+        entradas.push_str(&format!("100644 {sha}\t{}\0", c.ruta));
+    }
+    Ok(entradas)
+}
+
+/// Escribe `contenidos`, byte a byte, como blobs del almacen (por ficheros
+/// de `tmp` y un solo [`hashear`]) y devuelve su sha en el mismo orden. Lo
+/// comparten los [`Cambio`] de texto y [`blobs_de_bytes`].
+fn escribir_blobs(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    tmp: &Temporal,
+    contenidos: &[&[u8]],
+) -> Paso<Vec<String>> {
     let mut rutas = String::new();
-    for (i, c) in cambios.iter().enumerate() {
+    for (i, c) in contenidos.iter().enumerate() {
         let f = tmp.0.join(format!("blob-{i}"));
-        std::fs::write(&f, c.contenido.as_bytes()).map_err(|e| {
+        std::fs::write(&f, c).map_err(|e| {
             Informe::nuevo(op, Resultado::Error).diagnostico(error_de_fichero(&f, &e))
         })?;
         rutas.push_str(&texto(op, &f)?);
         rutas.push('\n');
     }
-    let shas = hashear(git, dir, op, &rutas, cambios.len())?;
-    let mut entradas = String::new();
-    for (c, sha) in cambios.iter().zip(&shas) {
-        entradas.push_str(&format!("100644 {sha}\t{}\0", c.ruta));
+    hashear(git, dir, op, &rutas, contenidos.len())
+}
+
+/// Solo para el legado de `tc2 actualizar` (TASK-212b): escribe en el
+/// almacen los `ficheros` (`(ruta, bytes)`), sin pasar por texto
+/// (`Cambio.contenido` es `String`), y devuelve sus [`Entrada`] con modo
+/// `100644`, en el mismo orden, para [`construir_commit_de_entradas`]. Sin
+/// ficheros no lanza nada.
+pub(crate) fn blobs_de_bytes(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    ficheros: &[(String, Vec<u8>)],
+) -> Paso<Vec<Entrada>> {
+    if ficheros.is_empty() {
+        return Ok(Vec::new());
     }
-    Ok(entradas)
+    let comun = dir_comun(git, dir, op)?;
+    let tmp = Temporal::nueva(&comun, op)?;
+    let contenidos: Vec<&[u8]> = ficheros.iter().map(|(_, b)| b.as_slice()).collect();
+    let shas = escribir_blobs(git, dir, op, &tmp, &contenidos)?;
+    Ok(ficheros
+        .iter()
+        .zip(shas)
+        .map(|((ruta, _), sha)| Entrada {
+            modo: "100644".to_owned(),
+            sha,
+            ruta: ruta.clone(),
+        })
+        .collect())
 }
 
 /// Un fichero de un arbol tal cual: modo, objeto y ruta (`ls-tree -r`).
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index f1788f3c..afb6709a 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -236,6 +236,10 @@ crate::i18n::textos! {
         es: "dos ficheros de tareas/ irian a {ruta}",
         en: "two files of tareas/ would go to {ruta}",
     }
+    LEGADO_OCUPADO {
+        es: "tareas/ ya trae {ruta}, donde iria el legado de ficheros de la 0.16",
+        en: "tareas/ already has {ruta}, where the 0.16 file legacy would go",
+    }
     NO_SE_ADELANTO {
         es: "la rama {rama} no se pudo adelantar ({estado})",
         en: "the branch {rama} could not be advanced ({estado})",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index eef5b0cc..5b2df09b 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -19,7 +19,8 @@
 //! [`formato2`] (TASK-064a): cada tarea lleva el `hash` del `tarea.md` que
 //! se escribira y `formato`, el de la config de la 2.0 que sale de la de la
 //! 0.16 y de la que declara el proyecto con `--config` (`a-declarar` sin
-//! ella).
+//! ella). El legado de ficheros (TASK-212b) da una accion por fichero que
+//! va a `legado/` de la rama de estado, con su `blob=` o su `hash=`.
 //!
 //! La orden la despacha `actualizar` sin `--cli` (`--cli` es la
 //! autoactualizacion de F2-12, [`crate::actualizar_cli`]).
@@ -99,6 +100,14 @@ impl Accion {
         self
     }
 
+    /// El valor de la clave opcional `clave`, si la lleva.
+    pub fn valor(&self, clave: &str) -> Option<&str> {
+        self.extra
+            .iter()
+            .find(|(k, _)| *k == clave)
+            .map(|(_, v)| v.as_str())
+    }
+
     /// La linea de la accion, en texto o en JSON.
     pub fn escribir(&self, json: bool) -> String {
         let extra: Vec<(&str, Option<&str>)> = self
@@ -142,6 +151,11 @@ pub struct Plan {
     /// leerlo. Fuera del hash.
     pub base: Option<String>,
     pub config_2: Option<String>,
+    /// Los bytes de cada fichero de `.git/taskcode/` que va al legado, por
+    /// su ruta de origen: la misma lectura que dio el `hash=` de su accion,
+    /// la que copia `historia::construir` (TASK-212b). Fuera del hash (el
+    /// hash ya lleva el suyo).
+    pub locales: BTreeMap<String, Vec<u8>>,
 }
 
 impl Plan {
@@ -430,6 +444,120 @@ fn config(plana: &[(String, serde_json::Value)], convertida: Option<&str>) -> Ve
     v
 }
 
+/// Un fichero de `.git/taskcode/` leido del disco: su ruta
+/// (`.git/taskcode/<rel>`, con `/`), sus bytes y si todo su nombre es UTF-8.
+struct Local {
+    ruta: String,
+    bytes: Vec<u8>,
+    utf8: bool,
+}
+
+/// Un error de E/S en `ruta`: para la orden, nunca es «0 ficheros».
+fn error_de_io(ruta: &Path, e: &std::io::Error) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(git::rama::error_de_fichero(ruta, e))
+}
+
+/// Los ficheros de `.git/taskcode/` de la carpeta comun `comun`, en orden de
+/// ruta, leidos una vez; `None` si la carpeta no existe (TASK-212b).
+fn leer_git_taskcode(comun: &Path) -> Result<Option<Vec<Local>>, Informe> {
+    let raiz = comun.join(legado::GIT_TASKCODE.trim_start_matches(".git/"));
+    match std::fs::symlink_metadata(&raiz) {
+        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
+        Err(e) => return Err(error_de_io(&raiz, &e)),
+        Ok(_) => {}
+    }
+    let mut v = Vec::new();
+    let mut pila = vec![(raiz, legado::GIT_TASKCODE.to_owned(), true)];
+    while let Some((dir, rel, utf8)) = pila.pop() {
+        for e in std::fs::read_dir(&dir).map_err(|e| error_de_io(&dir, &e))? {
+            let e = e.map_err(|e| error_de_io(&dir, &e))?;
+            let (p, nombre) = (e.path(), e.file_name());
+            let ruta = format!("{rel}/{}", nombre.to_string_lossy());
+            let utf8 = utf8 && nombre.to_str().is_some();
+            if e.file_type().map_err(|e| error_de_io(&p, &e))?.is_dir() {
+                pila.push((p, ruta, utf8));
+            } else {
+                let bytes = std::fs::read(&p).map_err(|e| error_de_io(&p, &e))?;
+                v.push(Local { ruta, bytes, utf8 });
+            }
+        }
+    }
+    v.sort_by(|a, b| a.ruta.cmp(&b.ruta));
+    Ok(Some(v))
+}
+
+/// El legado de ficheros (TASK-212b; ADR F1-12, adenda TASK-211): una accion
+/// por fichero que va al legado ([`legado::al_legado`]), con `a=` su
+/// destino en la rama de estado y su hash: `blob=`, el objeto de `base` (lo
+/// versionado se copia sin leerlo), o `hash=`, el sha256 de los bytes de
+/// `.git/taskcode/` (que guarda `plan.locales`); con la regla por defecto,
+/// `motivo=no-inventariado`. Sin `.git/taskcode/`, una linea `ausente`.
+/// Bloquean antes de escribir nada (decisiones de Carlos): un fichero con
+/// un token ([`legado::tiene_token`]; el plan no lo muestra) y un destino que
+/// la rama de estado no admite (`ruta-invalida`).
+fn legado_de_ficheros(
+    base: &[git::estado::Entrada],
+    textos: &BTreeMap<String, String>,
+    locales: Option<Vec<Local>>,
+    plan: &mut Plan,
+) -> Vec<Accion> {
+    /// La accion `a` del fichero que va a `al` y, detras, sus precondiciones.
+    fn anadir(
+        acciones: &mut Vec<Accion>,
+        plan: &mut Plan,
+        a: Accion,
+        al: &legado::AlLegado,
+        valida: bool,
+        token: bool,
+    ) {
+        let ruta = a.ruta.clone();
+        acciones.push(if al.inventariado {
+            a
+        } else {
+            a.con("motivo", legado::NO_INVENTARIADO)
+        });
+        let valida = valida && git::estado::ruta_valida(&al.destino);
+        for (motivo, si) in [("ruta-invalida", !valida), ("token", token)] {
+            if si {
+                plan.precondiciones += 1;
+                acciones.push(
+                    Accion::nueva(ruta.clone(), "precondicion", "bloquea").con("motivo", motivo),
+                );
+            }
+        }
+    }
+    let mut acciones = Vec::new();
+    for e in base {
+        let Some(al) = legado::al_legado(&e.ruta) else {
+            continue;
+        };
+        let token = textos
+            .get(&e.ruta)
+            .is_some_and(|t| legado::tiene_token(t.as_bytes()));
+        let a = Accion::nueva(e.ruta.clone(), "legado", "legado")
+            .con("a", al.destino.clone())
+            .con("blob", e.sha.clone());
+        anadir(&mut acciones, plan, a, &al, true, token);
+    }
+    let Some(locales) = locales else {
+        acciones.push(Accion::nueva(legado::GIT_TASKCODE, "legado", "ausente"));
+        return acciones;
+    };
+    for l in locales {
+        let Some(al) = legado::al_legado(&l.ruta) else {
+            continue;
+        };
+        let a = Accion::nueva(l.ruta.clone(), "legado", "legado")
+            .con("a", al.destino.clone())
+            .con("hash", distribucion::sha256::hex(&l.bytes))
+            .con("bytes", l.bytes.len().to_string());
+        let token = legado::tiene_token(&l.bytes);
+        anadir(&mut acciones, plan, a, &al, l.utf8, token);
+        plan.locales.insert(l.ruta, l.bytes);
+    }
+    acciones
+}
+
 /// La rama de estado y el marcador de una migracion a medias.
 fn estado_real(g: &Git, dir: &Path) -> Result<Vec<Accion>, Informe> {
     let rama = crate::huella::RAMA_ESTADO;
@@ -513,36 +641,48 @@ fn inventario_invalido(error: crate::i18n::Mensaje) -> Informe {
     declarado_invalido("inventario", &txt::INVENTARIO_INVALIDO, error)
 }
 
-/// Los bloques de adopcion (TASK-063b): uso, hecho a mano y lo que nombra
-/// TaskCode sin clasificar. Lee de una vez los ficheros fuera de `tareas/`.
-fn adopcion(
-    vista: &Vista<'_>,
-    inventario: Option<&[adopcion::Practica]>,
-    plan: &mut Plan,
-) -> Result<Vec<Accion>, Informe> {
-    let mut acciones = plan.uso.acciones();
+/// Los ficheros de la vista fuera de `tareas/` con su texto, leidos de una
+/// vez: los que leen la adopcion y el legado (TASK-212b).
+fn textos_fuera_de_tareas(vista: &Vista<'_>) -> Result<BTreeMap<String, String>, Informe> {
     let rutas: Vec<String> = vista
         .rutas()
         .into_iter()
         .filter(|r| r != "tareas" && !r.starts_with("tareas/"))
         .collect();
     let leidos = vista.leer_varios(&rutas).map_err(error_de)?;
-    let textos: BTreeMap<String, String> = rutas
+    Ok(rutas
         .into_iter()
         .zip(leidos)
         .filter_map(|(r, t)| t.map(|t| (r, t)))
-        .collect();
+        .collect())
+}
+
+/// Los bloques de adopcion (TASK-063b): uso, hecho a mano y lo que nombra
+/// TaskCode sin clasificar, sobre `textos` ([`textos_fuera_de_tareas`]).
+/// Lo que va al legado ya esta clasificado por el catalogo (TASK-212b).
+fn adopcion(
+    textos: &BTreeMap<String, String>,
+    inventario: Option<&[adopcion::Practica]>,
+    plan: &mut Plan,
+) -> Result<Vec<Accion>, Informe> {
+    let mut acciones = plan.uso.acciones();
     let mut clasificados: BTreeSet<&str> = BTreeSet::from([CONFIG]);
+    clasificados.extend(
+        textos
+            .keys()
+            .filter(|r| legado::al_legado(r).is_some())
+            .map(String::as_str),
+    );
     match inventario {
         Some(inv) => {
-            let (a, t) = adopcion::hecho_a_mano(inv, &textos).map_err(inventario_invalido)?;
+            let (a, t) = adopcion::hecho_a_mano(inv, textos).map_err(inventario_invalido)?;
             acciones.extend(a);
             plan.hecho_a_mano = Some(t);
             clasificados.extend(inv.iter().map(|p| p.fichero.as_str()));
         }
         None => acciones.push(Accion::nueva("-", "hecho-a-mano", "sin-inventario")),
     }
-    let (nombran, sin) = adopcion::sin_clasificar(&textos, &clasificados);
+    let (nombran, sin) = adopcion::sin_clasificar(textos, &clasificados);
     plan.nombran = nombran;
     plan.sin_clasificar = sin.len();
     acciones.extend(sin);
@@ -586,7 +726,7 @@ fn planificar_sobre(
         .next()
         .flatten();
     let mut plan = Plan {
-        base: Some(c),
+        base: Some(c.clone()),
         ..Plan::default()
     };
     // IMP-1 de la ronda 1: solo una config sin `---` o sin `formato: 2` es de
@@ -623,11 +763,15 @@ fn planificar_sobre(
     let mut acciones = movimientos(&vista, &mut plan)?;
     acciones.extend(config(&plana, convertida.as_deref()));
     plan.config_2 = convertida;
+    let textos = textos_fuera_de_tareas(&vista)?;
+    let base = git::estado::entradas_de_arbol(g, principal, NOMBRE, &c)?;
+    let locales = leer_git_taskcode(&git::estado::dir_comun(g, principal, NOMBRE)?)?;
+    acciones.extend(legado_de_ficheros(&base, &textos, locales, &mut plan));
     if comprobar_arbol {
         precondiciones_del_arbol(g, principal, &mut plan, &mut acciones)?;
     }
     acciones.extend(estado_real(g, principal)?);
-    acciones.extend(adopcion(&vista, inventario, &mut plan)?);
+    acciones.extend(adopcion(&textos, inventario, &mut plan)?);
     plan.acciones = acciones;
     Ok(plan)
 }
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index e130fba1..eb8719e2 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -10,7 +10,9 @@
 //!    `<ID>/...` en vez de `<carpeta>/<ID-slug>/...`, sin los `.gitkeep` de
 //!    las carpetas y con el trailer `Migrado-desde: <base>`;
 //! 3. el commit de formato 2: cada `tarea.md` convertido por
-//!    [`super::tarea_2`], el mismo camino que el `hash` del plan;
+//!    [`super::tarea_2`], el mismo camino que el `hash` del plan, y el
+//!    legado de ficheros bajo `legado/`, cada uno con el `blob=` o el
+//!    `hash=` de su accion (TASK-212b);
 //! 4. la rama de formato 2: el arbol de `base` sin `tareas/`, con `/tareas/`
 //!    en el `.gitignore` y la config de formato 2, y `base` como padre.
 //!
@@ -90,22 +92,65 @@ fn movimientos(plan: &Plan) -> Vec<Movimiento<'_>> {
         .iter()
         .filter(|a| a.clase == "tarea")
         .filter_map(|a| {
-            let valor = |k: &str| {
-                a.extra
-                    .iter()
-                    .find(|(c, _)| *c == k)
-                    .map(|(_, v)| v.as_str())
-            };
             Some(Movimiento {
                 origen: a.ruta.strip_prefix("tareas/")?,
-                destino: valor("a")?,
-                estado: valor("estado")?,
-                hash: valor("hash"),
+                destino: a.valor("a")?,
+                estado: a.valor("estado")?,
+                hash: a.valor("hash"),
             })
         })
         .collect()
 }
 
+/// Las entradas del legado de ficheros del plan (TASK-212b), en su destino
+/// `a=`: lo versionado, con el objeto y el modo de `base` si su `blob=` es
+/// el del plan; lo de `.git/taskcode/`, con los bytes de `plan.locales` (la
+/// lectura del plan) si su sha256 es el `hash=` del plan, escritos con
+/// [`ge::blobs_de_bytes`]. Si no, `rechazada motivo=plan-distinto`.
+fn de_legado(
+    g: &Git,
+    principal: &Path,
+    plan: &Plan,
+    base: &[Entrada],
+) -> Result<Vec<Entrada>, Informe> {
+    let por_ruta: BTreeMap<&str, &Entrada> = base.iter().map(|e| (e.ruta.as_str(), e)).collect();
+    let distinto = |ruta: &str| {
+        rechazada(
+            "plan-distinto",
+            Mensaje::nuevo(&txt::HASH_DISTINTO).con("tarea", ruta),
+        )
+    };
+    let mut v = Vec::new();
+    let mut locales = Vec::new();
+    for a in plan
+        .acciones
+        .iter()
+        .filter(|a| a.clase == "legado" && a.decision == "legado")
+    {
+        let Some(destino) = a.valor("a") else {
+            return Err(distinto(&a.ruta));
+        };
+        match (a.valor("blob"), a.valor("hash")) {
+            (Some(blob), None) => match por_ruta.get(a.ruta.as_str()) {
+                Some(e) if e.sha == blob => v.push(Entrada {
+                    ruta: destino.to_owned(),
+                    ..(*e).clone()
+                }),
+                _ => return Err(distinto(&a.ruta)),
+            },
+            (None, Some(hash)) => match plan.locales.get(&a.ruta) {
+                Some(b) if distribucion::sha256::hex(b) == hash => {
+                    locales.push((destino.to_owned(), b.clone()));
+                }
+                _ => return Err(distinto(&a.ruta)),
+            },
+            _ => return Err(distinto(&a.ruta)),
+        }
+    }
+    v.extend(ge::blobs_de_bytes(g, principal, NOMBRE, &locales)?);
+    Ok(v)
+}
+
 /// Las entradas del split en su sitio de la 2.0: lo de una carpeta de tarea
 /// del plan pasa a `<destino>/...`; el `.gitkeep` de una carpeta de estado
 /// se va (ADR F1-12); lo demas (`ROADMAP.md`, ficheros sueltos) se queda
@@ -217,17 +262,37 @@ pub fn construir(
         }
         cambios.push(Cambio::nuevo(format!("{}/tarea.md", m.destino), nuevo));
     }
-    let formato2 = ge::construir_commit(
-        g,
-        principal,
-        NOMBRE,
-        Some(&aplanado),
-        &cambios,
-        "taskcodetwo: tareas en formato 2\n",
-    )?
-    .unwrap_or_else(|| aplanado.clone());
+    // El legado de ficheros va en este mismo commit, sobre el arbol del
+    // aplanado (TASK-212b): sin pisar nada que ya este bajo `legado/`.
+    let de_base = ge::entradas_de_arbol(g, principal, NOMBRE, base)?;
+    let legado = de_legado(g, principal, plan, &de_base)?;
+    let prefijo = format!("{}/", super::legado::CARPETA);
+    if let Some(e) = aplanadas
+        .iter()
+        .find(|e| !legado.is_empty() && e.ruta.starts_with(&prefijo))
+    {
+        return Err(rechazada(
+            "destino-repetido",
+            Mensaje::nuevo(&txt::LEGADO_OCUPADO).con("ruta", e.ruta.as_str()),
+        ));
+    }
+    let formato2 = if cambios.is_empty() && legado.is_empty() {
+        aplanado.clone()
+    } else {
+        let mut entradas = aplanadas;
+        entradas.extend(legado);
+        ge::construir_commit_de_entradas(
+            g,
+            principal,
+            NOMBRE,
+            Some(&aplanado),
+            &entradas,
+            &cambios,
+            "taskcodetwo: tareas en formato 2\n",
+        )?
+    };
 
-    let codigo: Vec<Entrada> = ge::entradas_de_arbol(g, principal, NOMBRE, base)?
+    let codigo: Vec<Entrada> = de_base
         .into_iter()
         .filter(|e| !e.ruta.starts_with("tareas/"))
         .collect();
@@ -867,6 +932,65 @@ pub(super) mod tests {
         );
     }
 
+    /// TASK-212b: el commit de formato 2 copia los bytes de `.git/taskcode/`
+    /// de la lectura del plan (no relee el disco); unos bytes que ya no dan
+    /// el `hash=` o un `blob=` que no es el de la base salen `rechazada
+    /// motivo=plan-distinto`; y un `tareas/legado/` previo, `destino-repetido`.
+    #[test]
+    fn legado_de_la_lectura_del_plan() {
+        let (d, g) = repo_016("legado");
+        let local = d.join("repo").join(".git/taskcode/puertas.log");
+        std::fs::create_dir_all(local.parent().unwrap()).unwrap();
+        std::fs::write(&local, b"verde\xF1\n").unwrap();
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        std::fs::write(&local, b"rojo\n").unwrap();
+        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
+        let blob = |c: &str, p: &str| sh(&d, &r, &["rev-parse", &format!("{c}:{p}")]).unwrap();
+        // Los bytes de la lectura del plan, por su objeto (`sh` da texto).
+        let esperado = d.join("esperado.log");
+        std::fs::write(&esperado, b"verde\xF1\n").unwrap();
+        let objeto = sh(
+            &d,
+            &r,
+            &["hash-object", "--no-filters", esperado.to_str().unwrap()],
+        )
+        .unwrap();
+        assert_eq!(blob(&h.formato2, "legado/git-taskcode/puertas.log"), objeto);
+        assert_eq!(
+            blob(&h.formato2, "legado/.taskcode/config.yml"),
+            blob(&base, ".taskcode/config.yml")
+        );
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", &format!("{}^", h.formato2)]).unwrap(),
+            h.aplanado
+        );
+
+        let mut otro = plan.clone();
+        for b in otro.locales.values_mut() {
+            b.push(b'x');
+        }
+        let e = construir(&g, &r, &base, &otro, &config_2).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("plan-distinto"), "{e:?}");
+        let mut otro = plan.clone();
+        for a in otro.acciones.iter_mut().filter(|a| a.clase == "legado") {
+            for (k, v) in a.extra.iter_mut() {
+                if *k == "blob" {
+                    *v = "0".repeat(40);
+                }
+            }
+        }
+        let e = construir(&g, &r, &base, &otro, &config_2).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("plan-distinto"), "{e:?}");
+
+        std::fs::create_dir_all(r.join("tareas/legado")).unwrap();
+        std::fs::write(r.join("tareas/legado/x.md"), b"x\n").unwrap();
+        sh(&d, &r, &["add", "-A"]).unwrap();
+        sh(&d, &r, &["commit", "-q", "-m", "legado previo"]).unwrap();
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let e = construir(&g, &r, &base, &plan, &config_2).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("destino-repetido"), "{e:?}");
+    }
+
     /// C4 (pesado): sin `git subtree` (un `GIT_EXEC_PATH` vacio), sale
     /// `rechazada motivo=sin-subtree` sin crear refs ni objetos.
     #[test]
diff --git a/crates/tc2/src/migrar/legado.rs b/crates/tc2/src/migrar/legado.rs
index ce86f119..f16a4571 100644
--- a/crates/tc2/src/migrar/legado.rs
+++ b/crates/tc2/src/migrar/legado.rs
@@ -177,6 +177,140 @@ const OTRA_FM: usize = 32;
 /// va al legado y el plan lo avisa.
 pub const NO_INVENTARIADO: &str = "no-inventariado";
 
+/// La carpeta del legado de ficheros en la rama de estado (adenda TASK-211,
+/// «Tipos de destino»).
+pub const CARPETA: &str = "legado";
+
+/// La carpeta local de la 0.16 bajo la comun de git (filas 72-77).
+pub const GIT_TASKCODE: &str = ".git/taskcode";
+
+/// Donde va `.git/taskcode/` dentro del legado (filas 72-76): `ruta_valida`
+/// de la rama de estado no admite una parte `.git`.
+const EN_LEGADO_GIT: &str = "git-taskcode";
+
+/// Filas traducidas que ademas guardan su texto entero en el legado: la 35
+/// (`.taskcode/config-2.yml`, «texto entero en `legado/.taskcode/config-2.yml`»
+/// del ADR), decision de Carlos en TASK-212b.
+const TAMBIEN_EN_LEGADO: [u8; 1] = [35];
+
+/// Carpetas bajo las que un fichero sin fila va al legado (regla por
+/// defecto); uno de `tareas/` sin fila viaja con su tarea (`aplanar`).
+const BAJO_TASKCODE: [&str; 2] = [".taskcode/", ".git/taskcode/"];
+
+/// Si la fila es de rutas de fichero: ni `fm:` ni `cfg:` ni las que no son
+/// una ruta del repo (`tarea.md#cuerpo`, `git log -- tareas`,
+/// `<plugin>/...`, `~/...`).
+fn es_de_fichero(x: &Fila) -> bool {
+    !x.patron.starts_with("fm:")
+        && !x.patron.starts_with("cfg:")
+        && !x.patron.contains(['#', ' ', '<', '~'])
+}
+
+/// Las filas de fichero con su patron compilado, una vez por proceso.
+fn globs() -> &'static [(&'static Fila, globset::GlobMatcher)] {
+    static GLOBS: std::sync::OnceLock<Vec<(&'static Fila, globset::GlobMatcher)>> =
+        std::sync::OnceLock::new();
+    GLOBS.get_or_init(|| {
+        FILAS
+            .iter()
+            .filter(|x| es_de_fichero(x))
+            .filter_map(|x| {
+                let g = crate::glob::compilar(x.patron, crate::glob::Mayusculas::Iguales);
+                // Los patrones son constantes: el test `filas_de_fichero`
+                // comprueba que compilan todos.
+                Some((x, g.ok()?))
+            })
+            .collect()
+    })
+}
+
+/// La fila de fichero con la que casa `ruta` (relativa a la raiz del repo;
+/// lo de la carpeta comun, como `.git/taskcode/...`), la primera en orden.
+pub fn fila_fichero(ruta: &str) -> Option<&'static Fila> {
+    globs()
+        .iter()
+        .find(|(_, g)| g.is_match(ruta))
+        .map(|(x, _)| *x)
+}
+
+/// Un fichero que va al legado de la rama de estado.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct AlLegado {
+    /// Su ruta en la rama de estado, bajo [`CARPETA`].
+    pub destino: String,
+    /// Falso con la regla por defecto (el plan dice `motivo=no-inventariado`).
+    pub inventariado: bool,
+}
+
+/// Si `ruta` va al legado (TASK-212b) y a donde: las filas de tipo legado,
+/// las de [`TAMBIEN_EN_LEGADO`] y, sin fila, lo de `.taskcode/` y
+/// `.git/taskcode/`. `.git/taskcode/X` va a `legado/git-taskcode/X`; lo demas,
+/// a `legado/<ruta>`.
+pub fn al_legado(ruta: &str) -> Option<AlLegado> {
+    let inventariado = match fila_fichero(ruta) {
+        Some(x) if x.tipo == Tipo::Legado || TAMBIEN_EN_LEGADO.contains(&x.n) => true,
+        Some(_) => return None,
+        None if BAJO_TASKCODE.iter().any(|p| ruta.starts_with(p)) => false,
+        None => return None,
+    };
+    let destino = match ruta
+        .strip_prefix(GIT_TASKCODE)
+        .and_then(|r| r.strip_prefix('/'))
+    {
+        Some(r) => format!("{CARPETA}/{EN_LEGADO_GIT}/{r}"),
+        None => format!("{CARPETA}/{ruta}"),
+    };
+    Some(AlLegado {
+        destino,
+        inventariado,
+    })
+}
+
+/// Lo minimo que sigue a un prefijo de token para contar como uno: los de
+/// GitHub (`ghp_` y 36) y GitLab (`glpat-` y 20) son mas largos; la palabra
+/// sola en una documentacion no para nada.
+const CUERPO_DE_TOKEN: usize = 20;
+
+/// Si `bytes` lleva lo que parece una credencial: un token de GitHub
+/// (`ghp_...`) o de GitLab (`glpat-...`), o una URL `http(s)://` con usuario
+/// (`https://x@...`). Decision de Carlos en TASK-212b: un fichero asi no va
+/// al legado, que se publica con el push de la rama de estado sin vuelta
+/// atras. Mira bytes: vale para lo que no es UTF-8.
+pub fn tiene_token(bytes: &[u8]) -> bool {
+    // Lo que sigue a la posicion `i` y lo que la precede.
+    let tras = |i: usize| bytes.get(i..).unwrap_or_default();
+    let antes = |i: usize| bytes.get(..i).unwrap_or_default();
+    let con_prefijo = |prefijo: &[u8], extra: &[u8]| {
+        bytes.windows(prefijo.len()).enumerate().any(|(i, w)| {
+            w == prefijo
+                && tras(i + prefijo.len())
+                    .iter()
+                    .take_while(|b| b.is_ascii_alphanumeric() || extra.contains(b))
+                    .count()
+                    >= CUERPO_DE_TOKEN
+        })
+    };
+    let es_http = |previo: &[u8]| {
+        [&b"http"[..], b"https"].iter().any(|e| {
+            previo
+                .len()
+                .checked_sub(e.len())
+                .and_then(|desde| previo.get(desde..))
+                .is_some_and(|x| x.eq_ignore_ascii_case(e))
+        })
+    };
+    let url_con_usuario = bytes.windows(3).enumerate().any(|(i, w)| {
+        w == b"://"
+            && es_http(antes(i))
+            && tras(i + 3)
+                .iter()
+                .take_while(|b| !b.is_ascii_whitespace() && !b"/\"'<>`".contains(b))
+                .skip(1)
+                .any(|b| *b == b'@')
+    });
+    con_prefijo(b"ghp_", b"") || con_prefijo(b"glpat-", b"_-") || url_con_usuario
+}
+
 /// La fila de patron `patron`, tal cual.
 fn fila(patron: &str) -> Option<&'static Fila> {
     FILAS.iter().find(|x| x.patron == patron)
@@ -328,4 +462,103 @@ mod tests {
             }
         );
     }
+
+    /// TASK-212b: toda fila de fichero compila, y cada ruta va a su sitio:
+    /// las de tipo legado y la 35 al legado con su ruta (`.git/taskcode/`
+    /// bajo `git-taskcode/`), la regla por defecto solo bajo `.taskcode/` y
+    /// `.git/taskcode/`, y nada de lo demas (traducido, regenerado,
+    /// del-proyecto o sin fila fuera de esas carpetas).
+    #[test]
+    fn filas_de_fichero() {
+        let de_fichero = FILAS.iter().filter(|x| es_de_fichero(x)).count();
+        assert_eq!(globs().len(), de_fichero);
+        let a = |destino: &str, inventariado: bool| {
+            Some(AlLegado {
+                destino: destino.to_owned(),
+                inventariado,
+            })
+        };
+        for (ruta, esperado) in [
+            (
+                ".taskcode/config.yml",
+                a("legado/.taskcode/config.yml", true),
+            ),
+            (
+                ".taskcode/config-2.yml",
+                a("legado/.taskcode/config-2.yml", true),
+            ),
+            (
+                ".taskcode/doctor-deploy.yml",
+                a("legado/.taskcode/doctor-deploy.yml", true),
+            ),
+            (".taskcode/otro.yml", a("legado/.taskcode/otro.yml", false)),
+            ("docs/BOARD.md", a("legado/docs/BOARD.md", true)),
+            ("docs/INDEX.md", a("legado/docs/INDEX.md", true)),
+            ("docs/METRICAS.md", a("legado/docs/METRICAS.md", true)),
+            (
+                "docs/registro-puertas.md",
+                a("legado/docs/registro-puertas.md", true),
+            ),
+            (
+                "docs/doctor-deploy/a/b.md",
+                a("legado/docs/doctor-deploy/a/b.md", true),
+            ),
+            (
+                ".git/taskcode/gitflow/gitflow-2026-11-16.log",
+                a("legado/git-taskcode/gitflow/gitflow-2026-11-16.log", true),
+            ),
+            (
+                ".git/taskcode/puertas.log",
+                a("legado/git-taskcode/puertas.log", true),
+            ),
+            (
+                ".git/taskcode/progreso-contador",
+                a("legado/git-taskcode/progreso-contador", true),
+            ),
+            (
+                ".git/taskcode/otro/x.txt",
+                a("legado/git-taskcode/otro/x.txt", false),
+            ),
+            (".git/taskcode/cadena.lock", None),
+            ("CHANGELOG.md", None),
+            ("docs/otro.md", None),
+            ("tareas/ROADMAP.md", None),
+            ("tareas/04-terminadas/TASK-001/tarea.md", None),
+            ("src/main.rs", None),
+            (".claude/settings.json", None),
+        ] {
+            assert_eq!(al_legado(ruta), esperado, "{ruta}");
+        }
+    }
+
+    /// TASK-212b (decision de Carlos): los tokens de GitHub y GitLab y una
+    /// URL con usuario se ven, tambien entre bytes que no son UTF-8; la
+    /// palabra sola, una URL sin usuario o un correo, no.
+    #[test]
+    fn tokens() {
+        let cuerpo = "A1".repeat(10);
+        for si in [
+            format!("x ghp_{cuerpo} y"),
+            format!("glpat-{}", "a_-".repeat(7)),
+            "remote = https://ana:secreto@github.com/x".to_owned(),
+            "HTTP://ana@host".to_owned(),
+            format!("\u{f1}ghp_{cuerpo}"),
+        ] {
+            assert!(tiene_token(si.as_bytes()), "{si}");
+        }
+        let mut crudo = vec![0xF1, b' '];
+        crudo.extend_from_slice(format!("ghp_{cuerpo}").as_bytes());
+        assert!(tiene_token(&crudo));
+        for no in [
+            "los tokens ghp_ y glpat- no van al legado".to_owned(),
+            format!("ghp_{}", "a".repeat(CUERPO_DE_TOKEN - 1)),
+            "https://github.com/ana/x".to_owned(),
+            "correo ana@ejemplo.com".to_owned(),
+            "https://@host".to_owned(),
+            "ftp://ana@host".to_owned(),
+            "https://host/ruta@v1".to_owned(),
+        ] {
+            assert!(!tiene_token(no.as_bytes()), "{no}");
+        }
+    }
 }
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-212b/tarea.md                                                                        | 46 ----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-212b/tarea.md                                                                         | 66 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 66 insertions(+), 46 deletions(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs" ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/convivencia_016.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 333 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 crates/tc2/tests/comun/mod.rs           |  15 +++++++
 crates/tc2/tests/convivencia_016.rs     |  15 +------
 3 files changed, 348 insertions(+), 15 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `valor` (crates/tc2/src/migrar.rs:104) ~ `Valor` (crates/tc2/src/contrato.rs:81), `valor` (crates/tc2/src/contrato.rs:145), `valor` (crates/tc2/src/doctor/mod.rs:107) y 2 mas
- `Local` (crates/tc2/src/migrar.rs:449) ~ `Local` (crates/tc2/src/estado/lectura.rs:239), `local` (crates/tc2/src/hallazgos/mod.rs:2068)
- `anadir` (crates/tc2/src/migrar.rs:505) ~ `anadir` (crates/tc2/src/carril.rs:296), `anadir` (crates/tc2/src/git/rama.rs:390), `anadir` (crates/tc2/src/init/aplicar.rs:91) y 1 mas
- `de_legado` (crates/tc2/src/migrar/historia.rs:110) ~ `Delegado` (crates/tc2/src/auto/fase.rs:13)
- `es_de_fichero` (crates/tc2/src/migrar/legado.rs:203) ~ `desde_fichero` (crates/tc2/src/plataforma/app_github.rs:140)
- `globs` (crates/tc2/src/migrar/legado.rs:210) ~ `globs` (crates/tc2/src/seleccion/mod.rs:133)
- `tokens` (crates/tc2/src/migrar/legado.rs:538) ~ `token` (crates/tc2/src/plataforma/app_github.rs:282), `token` (crates/tc2/src/plataforma/conexion.rs:77), `token` (crates/tc2/src/plataforma/credenciales.rs:125) y 4 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `AlLegado` (crates/tc2/src/migrar/legado.rs:238) ~ `al_legado` (crates/tc2/src/migrar/legado.rs:249)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `valor` (crates/tc2/src/migrar.rs:104) ~ `valor` (crates/tc2/src/doctor/mod.rs:107): 100 %

