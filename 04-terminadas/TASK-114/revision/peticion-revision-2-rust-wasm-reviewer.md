# Peticion de revision — TASK-114 (ronda 2)

- Tarea: TASK-114 — F2-12b Lanzador del plugin que fija la version del CLI
- Rama revisada: feature/task-114-f2-12b-lanzador-del-plugin-que-fija-la-v
- Rama base: develop
- Commit revisado (HEAD): c5328541cf67a65f2acad7603b292f4571ab9962
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-114 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 68c163bd8a991a72c346bd3d964eabdfea5797d2 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (10 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-2-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-114/tarea.md
- tareas/03-en-revision/TASK-114/planificacion/
- docs/distribucion/instalar.md
- plugin/bin/tc2
- plugin/bin/tc2.cmd
- plugin/bin/tc2.ps1
- xtask/src/lanzadores.rs
- xtask/src/workflows.rs

## Hallazgos de la ronda 1 pendientes de verificar

Tus 3 hallazgo(s) MENOR de la ronda 1 no se reverifican (los comprueba
quien coordina): recibes esta ronda porque la correccion
toca ficheros de tu dominio. Revisa en el diff de esta ronda lo que la correccion
cambia en tu terreno y si abre un fallo.

## Commits a revisar (git log 68c163bd8a991a72c346bd3d964eabdfea5797d2..HEAD)

````
c532854 fix(TASK-114): autorrevision de la correccion de PSModulePath
1d40b1c fix(TASK-114): tc2.ps1 usa los modulos de serie de su PowerShell
bf536c2 fix(TASK-114): estado de los menores de la ronda 1 en informes y autorrevision
ea573cc fix(TASK-114): menores de la ronda 1 de revision
e44ae1f chore(TASK-114): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 68c163bd8a991a72c346bd3d964eabdfea5797d2..HEAD)

````diff
diff --git a/docs/distribucion/instalar.md b/docs/distribucion/instalar.md
index 7830080..6363c94 100644
--- a/docs/distribucion/instalar.md
+++ b/docs/distribucion/instalar.md
@@ -363,7 +363,12 @@ tc2 compatible --protocolo 1-1
 ```
 
 Si el protocolo no cae en el rango, `compatible` sale con `rechazada` (3),
-`motivo=protocolo-incompatible` y el arreglo `tc2 actualizar --cli`. El
+`motivo=protocolo-incompatible` y un arreglo que depende de hacia dónde va el
+desajuste y de quién gestiona ese `tc2`: si el `tc2` es más nuevo que el
+rango, o es el de la caché del plugin, `arreglo=actualizar-el-plugin`; si es
+más viejo y lo puso el instalador, `arreglo=tc2 actualizar --cli`; si es más
+viejo y lo puso un gestor de paquetes,
+`arreglo=actualizar-con-el-gestor gestor=<g>`. El
 `cli.lock` del plugin lo genera `cargo xtask cli-lock <SHA256SUMS> [--tag
 <tag>]` desde el `SHA256SUMS` de la release, nunca desde un build local.
 
diff --git a/plugin/bin/tc2 b/plugin/bin/tc2
index 92f08e1..8a7e01f 100755
--- a/plugin/bin/tc2
+++ b/plugin/bin/tc2
@@ -271,7 +271,7 @@ main() {
   if [ "$#" -eq 2 ] && [ "$1" = estado ] && [ "$2" = --stdin ]; then
     usar_aparte "$@" ||
       fallo "tc2 $lock_version no esta en la cache ($bin) y la status line no lo descarga" \
-        "lo baja el primer hook de la sesion, o ejecuta: '$dir/tc2' version"
+        "lo baja la primera orden de tc2 que no sea la status line; por ejemplo: '$(cd "$dir" && pwd)/tc2' version"
   fi
 
   alias_p12=$(detectar_alias)
diff --git a/plugin/bin/tc2.cmd b/plugin/bin/tc2.cmd
index 779ef95..e273796 100644
--- a/plugin/bin/tc2.cmd
+++ b/plugin/bin/tc2.cmd
@@ -1,20 +1,45 @@
 @echo off
 rem Lanzador del plugin TaskCodeTwo para cmd en Windows (TASK-114, F2-12b;
-rem ADR F1-14, punto 4). Solo el camino caliente: lee la version de
-rem ..\cli.lock y ejecuta %LOCALAPPDATA%\taskcodetwo\cli\<version>\tc2.exe con
-rem los mismos argumentos y su codigo de salida. Si no esta, o la version trae
-rem algo que no sea [0-9A-Za-z.-] (o ..), delega en tc2.ps1, que valida
-rem cli.lock, baja el binario y comprueba su sha256.
+rem ADR F1-14, punto 4). Lee la version de ..\cli.lock y ejecuta
+rem %LOCALAPPDATA%\taskcodetwo\cli\<version>\tc2.exe con los mismos argumentos
+rem (%*) y su codigo de salida. Si no esta, o la version trae algo que no sea
+rem [0-9A-Za-z.-] (o ..), llama a tc2.ps1 con TC2_LANZADOR_RUTA: valida
+rem cli.lock, baja el binario y comprueba su sha256, o elige un tc2.exe
+rem aparte, y escribe su ruta en ese fichero sin ejecutarlo. Lo ejecuta este
+rem .cmd con %*, porque Windows PowerShell 5.1 pierde las comillas de dentro
+rem y los argumentos vacios; si tc2.ps1 falla, se sale con su codigo. El de
+rem la cache se ejecuta por su ruta de %LOCALAPPDATA%: la del fichero pasa por
+rem la pagina de codigos de la consola.
 rem Sin bloques entre parentesis: %ERRORLEVEL% se lee tras cada orden.
 setlocal
 set "tc2_v="
+set "tc2_mal=1"
 if exist "%~dp0..\cli.lock" for /f "usebackq tokens=1,* delims=: " %%a in ("%~dp0..\cli.lock") do if "%%a"=="version" set "tc2_v=%%~b"
 if not defined tc2_v goto frio
-for /f "delims=0123456789.-abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ" %%x in ("%tc2_v%") do goto frio
-if not "%tc2_v:..=%"=="%tc2_v%" goto frio
+rem La version se mira como !tc2_v!, que se expande despues de analizar la
+rem linea: un " o un & de cli.lock ni se ejecuta ni rompe el analisis. Solo
+rem aqui hay expansion retardada; donde se expande %* no (romperia los !).
+setlocal EnableDelayedExpansion
+set "tc2_mal="
+for /f "delims=0123456789.-abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ" %%x in ("!tc2_v!") do set "tc2_mal=1"
+if not "!tc2_v:..=!"=="!tc2_v!" set "tc2_mal=1"
+endlocal & set "tc2_mal=%tc2_mal%"
+if defined tc2_mal goto frio
 if not exist "%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" goto frio
+:caliente
 "%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" %*
 exit /b %ERRORLEVEL%
 :frio
+set "TC2_LANZADOR_RUTA=%TEMP%\tc2-lanzador-%RANDOM%-%RANDOM%-%RANDOM%.ruta"
 powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%~dp0tc2.ps1" %*
+set "tc2_codigo=%ERRORLEVEL%"
+set "tc2_exe="
+if exist "%TC2_LANZADOR_RUTA%" set /p tc2_exe=<"%TC2_LANZADOR_RUTA%"
+if exist "%TC2_LANZADOR_RUTA%" del /f /q "%TC2_LANZADOR_RUTA%"
+set "TC2_LANZADOR_RUTA="
+if not "%tc2_codigo%"=="0" exit /b %tc2_codigo%
+if not defined tc2_mal if exist "%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" goto caliente
+if not defined tc2_exe echo tc2-lanzador: ERROR: tc2.ps1 no dejo la ruta del binario 1>&2
+if not defined tc2_exe exit /b 3
+"%tc2_exe%" %*
 exit /b %ERRORLEVEL%
diff --git a/plugin/bin/tc2.ps1 b/plugin/bin/tc2.ps1
index 9008cd5..b63ab5f 100644
--- a/plugin/bin/tc2.ps1
+++ b/plugin/bin/tc2.ps1
@@ -5,7 +5,14 @@
 #
 # Ejecuta, con los mismos argumentos y el mismo codigo de salida, el tc2.exe de
 # la version que fija ..\cli.lock, desde
-# %LOCALAPPDATA%\taskcodetwo\cli\<version>\tc2.exe. Si no esta en la cache:
+# %LOCALAPPDATA%\taskcodetwo\cli\<version>\tc2.exe. Los argumentos se pasan
+# con una linea escapada a mano (Invoke-Tc2): la 5.1, con &, pierde las
+# comillas de dentro y los argumentos vacios.
+#
+# Con TC2_LANZADOR_RUTA (el modo de tc2.cmd) no ejecuta nada: deja el binario
+# y escribe su ruta en ese fichero; tc2.cmd lo ejecuta con %*.
+#
+# Si no esta en la cache:
 #
 # - lo baja de `base_url` a un temporal con el pid junto al destino, comprueba
 #   el sha256 de cli.lock y solo entonces lo renombra: el nombre final siempre
@@ -145,6 +152,38 @@ function Get-Tc2Lanzador([string[]]$argumentos) {
         return $null
     }
 
+    # Baja $url a un temporal con el pid junto a $final, comprueba el sha256 y
+    # solo entonces lo renombra a $final, que asi siempre es un binario
+    # comprobado. Devuelve el error de la descarga si no se pudo bajar y $null
+    # si el binario quedo; si el hash no casa, Fallo. Si el renombrado falla
+    # pero $final ya es el bueno (otro lanzador a la vez), vale.
+    function Install-EnCache([string]$url, [string]$sha256, [string]$final) {
+        $dir = Split-Path -Parent $final
+        $tmp = Join-Path $dir ".tc2-$(Split-Path -Leaf $dir)-$PID.descarga"
+        try {
+            try {
+                Get-Descarga $url $tmp
+            } catch {
+                return $_.Exception.Message
+            }
+            $real = Get-Sha256 $tmp
+            if ($real -cne $sha256) {
+                Fallo "el sha256 de $url ($real) no casa con cli.lock ($sha256); no se ha guardado nada" "repite; si sigue, avisa en https://github.com/$repo/issues"
+            }
+            try {
+                Move-Item -LiteralPath $tmp -Destination $final
+            } catch {
+                $hay = Test-Path -LiteralPath $final -PathType Leaf
+                if (-not ($hay -and (Get-Sha256 $final) -ceq $sha256)) {
+                    Fallo "no se pudo dejar el binario en $final ($($_.Exception.Message))" "comprueba el permiso de escritura en $dir y repite"
+                }
+            }
+        } finally {
+            Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
+        }
+        return $null
+    }
+
     $reinstalar = 'reinstala el plugin taskcodetwo con /plugin en Claude Code'
     $rutaLock = Join-Path $PSScriptRoot '..\cli.lock'
     if (-not (Test-Path -LiteralPath $rutaLock -PathType Leaf)) {
@@ -175,7 +214,7 @@ function Get-Tc2Lanzador([string[]]$argumentos) {
         if ($r) {
             return $r
         }
-        Fallo "tc2 $($lock.version) no esta en la cache ($final) y la status line no lo descarga" "lo baja el primer hook de la sesion, o ejecuta: & '$PSCommandPath' version"
+        Fallo "tc2 $($lock.version) no esta en la cache ($final) y la status line no lo descarga" "lo baja la primera orden de tc2 que no sea la status line; por ejemplo: & '$PSCommandPath' version"
     }
 
     $alias = Get-AliasP12
@@ -200,48 +239,63 @@ function Get-Tc2Lanzador([string[]]$argumentos) {
     [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
 
     New-Item -ItemType Directory -Force -Path $cache | Out-Null
-    $tmp = Join-Path $cache ".tc2-$($lock.version)-$PID.descarga"
-    try {
-        try {
-            Get-Descarga $url $tmp
-        } catch {
-            $sinRed = $_.Exception.Message
-            Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
-            $r = Use-Aparte $lock.protocolo
-            if ($r) {
-                return $r
-            }
-            [Console]::Error.WriteLine($sinRed)
-            [Console]::Error.WriteLine("tc2-lanzador: ERROR: no se pudo bajar $url y no hay un tc2.exe compatible en el PATH")
-            [Console]::Error.WriteLine("tc2-lanzador: arreglo: comprueba la conexion y repite, o baja ese fichero a mano y dejalo como $final")
-            return @{ Exe = $null; Codigo = 4 }
-        }
-        $real = Get-Sha256 $tmp
-        if ($real -cne $lock.sha256) {
-            Fallo "el sha256 de $url ($real) no casa con cli.lock ($($lock.sha256)); no se ha guardado nada" "repite; si sigue, avisa en https://github.com/$repo/issues"
-        }
-        try {
-            Move-Item -LiteralPath $tmp -Destination $final
-        } catch {
-            $hay = Test-Path -LiteralPath $final -PathType Leaf
-            if (-not ($hay -and (Get-Sha256 $final) -ceq $lock.sha256)) {
-                Fallo "no se pudo dejar el binario en $final ($($_.Exception.Message))" "comprueba el permiso de escritura en $cache y repite"
-            }
+    $sinRed = Install-EnCache $url $lock.sha256 $final
+    if ($sinRed) {
+        $r = Use-Aparte $lock.protocolo
+        if ($r) {
+            return $r
         }
-    } finally {
-        Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
+        [Console]::Error.WriteLine($sinRed)
+        [Console]::Error.WriteLine("tc2-lanzador: ERROR: no se pudo bajar $url y no hay un tc2.exe compatible en el PATH")
+        [Console]::Error.WriteLine("tc2-lanzador: arreglo: comprueba la conexion y repite, o baja ese fichero a mano y dejalo como $final")
+        return @{ Exe = $null; Codigo = 4 }
     }
     return @{ Exe = $final; Codigo = 0 }
 }
 
+# La linea de argumentos que CommandLineToArgvW (y el arranque de tc2) parte
+# en $argumentos tal cual: entre comillas lo que este vacio o lleve blancos
+# o comillas, \" por cada comilla y dobladas las barras que van antes de una
+# comilla. Inicia tc2 sin redirigir nada (hereda stdin, stdout y stderr) y
+# devuelve su codigo de salida.
+function Invoke-Tc2([string]$exe, [string[]]$argumentos) {
+    $partes = foreach ($a in $argumentos) {
+        if ($a -cmatch '^[^\s"]+\z') {
+            $a
+        } else {
+            '"' + ($a -replace '(\\*)"', '$1$1\"' -replace '(\\+)$', '$1$1') + '"'
+        }
+    }
+    # Sin cmdlets: aqui PSModulePath ya es el de quien lanzo esto.
+    $info = [System.Diagnostics.ProcessStartInfo]::new()
+    $info.FileName = $exe
+    $info.Arguments = $partes -join ' '
+    $info.UseShellExecute = $false
+    $proceso = [System.Diagnostics.Process]::Start($info)
+    $proceso.WaitForExit()
+    return $proceso.ExitCode
+}
+
+# Lanzada desde una sesion de pwsh 7, PSModulePath trae primero los modulos
+# de la 7, que la 5.1 no carga (Get-FileHash no se reconoce). Mientras se
+# elige el binario, solo los de serie de esta PowerShell; tc2 recibe el
+# PSModulePath de antes.
+$psModulePath = $env:PSModulePath
+$env:PSModulePath = "$PSHOME\Modules"
 try {
     $tc2 = Get-Tc2Lanzador $args
 } catch {
     [Console]::Error.WriteLine("$($_.Exception.Message)")
     exit 3
+} finally {
+    $env:PSModulePath = $psModulePath
 }
 if (-not $tc2.Exe) {
     exit $tc2.Codigo
 }
-& $tc2.Exe @args
-exit $LASTEXITCODE
+if ($env:TC2_LANZADOR_RUTA) {
+    # En la pagina de codigos de la consola, que es con la que lee set /p.
+    [IO.File]::WriteAllBytes($env:TC2_LANZADOR_RUTA, [Console]::OutputEncoding.GetBytes($tc2.Exe))
+    exit 0
+}
+exit (Invoke-Tc2 $tc2.Exe $args)
diff --git a/xtask/src/lanzadores.rs b/xtask/src/lanzadores.rs
index c64f41c..50e2fb1 100644
--- a/xtask/src/lanzadores.rs
+++ b/xtask/src/lanzadores.rs
@@ -154,9 +154,9 @@ fn la_tabla_de_alias_de_los_lanzadores_es_la_de_p12() {
 }
 
 /// sh sin `\r` (lo ejecuta su shebang) y `.cmd` con CRLF (lo lee cmd.exe),
-/// los tres ASCII; en el `.cmd`, cada ejecucion va seguida de
-/// `exit /b %ERRORLEVEL%` y sin bloques entre parentesis (alli `%ERRORLEVEL%`
-/// se leeria antes de ejecutar).
+/// los tres ASCII; en el `.cmd`, cada ejecucion va seguida de la lectura de
+/// `%ERRORLEVEL%` y sin bloques entre parentesis (alli `%ERRORLEVEL%` se
+/// leeria antes de ejecutar).
 #[test]
 fn lanzadores_ascii_con_sus_finales_de_linea() {
     let (sh, ps1, cmd) = (leer_del_repo(SH), leer_del_repo(PS1), leer_del_repo(CMD));
@@ -166,7 +166,7 @@ fn lanzadores_ascii_con_sus_finales_de_linea() {
     assert!(sh.starts_with("#!/bin/sh\n"));
     assert!(!sh.contains('\r'), "{SH} tiene \\r");
     assert_eq!(sh.lines().last(), Some("main \"$@\""));
-    assert_eq!(ps1.lines().last(), Some("exit $LASTEXITCODE"));
+    assert_eq!(ps1.lines().last(), Some("exit (Invoke-Tc2 $tc2.Exe $args)"));
     assert_eq!(
         cmd.matches('\n').count(),
         cmd.matches("\r\n").count(),
@@ -176,15 +176,23 @@ fn lanzadores_ascii_con_sus_finales_de_linea() {
     let ejecuciones: Vec<usize> = (0..lineas.len())
         .filter(|&i| lineas[i].ends_with(" %*"))
         .collect();
-    assert_eq!(ejecuciones.len(), 2, "{CMD}: el exe y tc2.ps1");
+    assert_eq!(
+        ejecuciones.len(),
+        3,
+        "{CMD}: el exe de la cache, tc2.ps1 y el exe que deja tc2.ps1"
+    );
     for i in ejecuciones {
-        assert_eq!(
-            lineas.get(i + 1),
-            Some(&"exit /b %ERRORLEVEL%"),
-            "{}",
-            lineas[i]
-        );
-        assert!(lineas[i].starts_with('"') || lineas[i].contains(" -File \"%~dp0"));
+        let tras = if lineas[i].starts_with('"') {
+            "exit /b %ERRORLEVEL%"
+        } else {
+            assert!(
+                lineas[i].contains(" -File \"%~dp0tc2.ps1\" "),
+                "{}",
+                lineas[i]
+            );
+            "set \"tc2_codigo=%ERRORLEVEL%\""
+        };
+        assert_eq!(lineas.get(i + 1), Some(&tras), "{}", lineas[i]);
     }
     assert!(
         !lineas
@@ -441,14 +449,7 @@ fn la_descarga_solo_deja_en_la_cache_un_binario_comprobado() {
                 ("FALSO_CODIGO", codigo),
             ],
         );
-        let mut quedan: Vec<String> = std::fs::read_dir(dir.join("cli").join("2.0.0"))
-            .map(|d| {
-                d.flatten()
-                    .map(|e| e.file_name().to_string_lossy().into_owned())
-                    .collect()
-            })
-            .unwrap_or_default();
-        quedan.sort();
+        let quedan = ficheros(&dir.join("cli").join("2.0.0"));
         let contenido = std::fs::read_to_string(dir.join("cli").join("2.0.0").join("tc2"));
         let _ = std::fs::remove_dir_all(&dir);
         (r, quedan, contenido.ok())
@@ -472,3 +473,353 @@ fn la_descarga_solo_deja_en_la_cache_un_binario_comprobado() {
     assert_eq!(r, Ok("devuelve 1".to_owned()));
     assert!(quedan.is_empty(), "{quedan:?}");
 }
+
+/// Q-MEN-6 de la ronda 1: `Install-EnCache` de `tc2.ps1` baja a un temporal
+/// con el pid y solo renombra al nombre final lo que casa con el sha256; con
+/// el hash equivocado sale con el codigo de error y no queda nada, y con la
+/// descarga cortada devuelve el error sin dejar nada. Como la de sh, con un
+/// `Get-Descarga` falso que escribe y, si se le pide, falla.
+#[test]
+fn la_descarga_de_ps1_solo_deja_en_la_cache_un_binario_comprobado() {
+    let ps1 = leer_del_repo(PS1);
+    let funciones: String = ["Get-Sha256", "Install-EnCache"]
+        .iter()
+        .map(|n| funcion_ps1(&ps1, n))
+        .collect();
+    let correr = |suma: &str, cortada: bool| {
+        let dir = temporal("cache-ps1");
+        let cache = dir.join("cli").join("2.0.0");
+        std::fs::create_dir_all(&cache).unwrap_or_else(|e| panic!("{e}"));
+        let r = powershell(&format!(
+            "{CABECERA_PS1}$repo = 'o/r'\n\
+             function Get-Descarga([string]$url, [string]$fichero) {{\n    \
+             [IO.File]::WriteAllText($fichero, 'binario')\n    \
+             if (${cortada}) {{ throw 'cortada' }}\n}}\n\
+             {funciones}\n\
+             try {{\n    \
+             $r = Install-EnCache 'http://127.0.0.1:1/tc2-x' '{suma}' '{}'\n    \
+             if ($r) {{ \"devuelve $r\" }}\n\
+             }} catch {{\n    \
+             [Console]::Error.WriteLine($_.Exception.Message)\n    exit 3\n}}\n",
+            cache.join("tc2.exe").to_string_lossy().replace('\'', "''")
+        ));
+        let quedan = ficheros(&cache);
+        let contenido = std::fs::read_to_string(cache.join("tc2.exe"));
+        let _ = std::fs::remove_dir_all(&dir);
+        (r, quedan, contenido.ok())
+    };
+    let buena = sha256::hex(b"binario");
+    // Bueno: solo el binario, con lo bajado.
+    let (r, quedan, contenido) = correr(&buena, false);
+    assert_eq!(r, Ok(String::new()));
+    assert_eq!(quedan, ["tc2.exe"]);
+    assert_eq!(contenido.as_deref(), Some("binario"));
+    // Hash que no casa: sale con 3 y no queda nada.
+    let (r, quedan, _) = correr(&"0".repeat(64), false);
+    assert!(
+        r.as_ref()
+            .is_err_and(|e| e.starts_with("Some(3)") && e.contains("no casa con cli.lock")),
+        "{r:?}"
+    );
+    assert!(quedan.is_empty(), "{quedan:?}");
+    // Descarga cortada: devuelve el error, sin nada.
+    let (r, quedan, _) = correr(&buena, true);
+    assert_eq!(r, Ok("devuelve cortada".to_owned()));
+    assert!(quedan.is_empty(), "{quedan:?}");
+}
+
+/// Los ficheros de `dir`, ordenados; ninguno si no existe.
+fn ficheros(dir: &std::path::Path) -> Vec<String> {
+    let mut v: Vec<String> = std::fs::read_dir(dir)
+        .map(|d| {
+            d.flatten()
+                .map(|e| e.file_name().to_string_lossy().into_owned())
+                .collect()
+        })
+        .unwrap_or_default();
+    v.sort();
+    v
+}
+
+/// Los lanzadores de Windows ejecutados de verdad, con un `tc2.exe` de
+/// mentira (un eco compilado con el `rustc` de la build) que se baja de un
+/// servidor en 127.0.0.1.
+#[cfg(windows)]
+mod en_windows {
+    use std::io::{Read, Write};
+    use std::net::TcpListener;
+    use std::path::{Path, PathBuf};
+    use std::process::{Command, Stdio};
+    use std::sync::OnceLock;
+
+    use distribucion::{TARGETS, sha256};
+
+    use super::{CMD, PS1, ficheros, temporal};
+    use crate::instaladores::leer_del_repo;
+
+    /// Imprime sus argumentos entre corchetes y lo que le llega por la
+    /// entrada, y sale con 7; a `compatible` responde 0 sin mas, como un
+    /// `tc2` aparte compatible.
+    const ECO_RS: &str = "use std::io::Read;\nfn main() {\n    \
+        let a: Vec<String> = std::env::args().skip(1).collect();\n    \
+        if a.first().is_some_and(|x| x == \"compatible\") {\n        \
+        std::process::exit(0);\n    }\n    \
+        let mut e = String::new();\n    \
+        let _ = std::io::stdin().read_to_string(&mut e);\n    \
+        let mut s = format!(\"n={}\", a.len());\n    \
+        for x in &a {\n        s.push_str(&format!(\" [{x}]\"));\n    }\n    \
+        println!(\"{s} entrada=[{e}]\");\n    std::process::exit(7);\n}\n";
+
+    /// Los argumentos que pierde Windows PowerShell 5.1 al llamar a un exe
+    /// con `&` (Q-MEN-1 de la ronda 1).
+    const RAROS: [&str; 5] = ["a b", "c\"d", "", "*", "x&y"];
+    const ESPERADO: &str = "n=5 [a b] [c\"d] [] [*] [x&y] entrada=[entrada]";
+
+    /// La carpeta de LOCALAPPDATA, con letras que no estan en las paginas de
+    /// codigos de consola de Europa occidental (850, 437): la ruta de la cache
+    /// no puede pasar por ellas.
+    const LOCAL: &str = "local-\u{142}\u{f3}d\u{17a}-\u{732b}";
+
+    /// Los bytes del eco, compilado una vez por ejecucion de las pruebas.
+    fn eco() -> &'static [u8] {
+        static ECO: OnceLock<Vec<u8>> = OnceLock::new();
+        ECO.get_or_init(|| {
+            let dir = temporal("eco");
+            let fuente = dir.join("eco.rs");
+            let exe = dir.join("eco.exe");
+            std::fs::write(&fuente, ECO_RS).unwrap_or_else(|e| panic!("{e}"));
+            let rustc = Path::new(env!("CARGO")).with_file_name("rustc.exe");
+            let estado = Command::new(&rustc)
+                .arg(&fuente)
+                .arg("-o")
+                .arg(&exe)
+                .current_dir(&dir)
+                .status()
+                .unwrap_or_else(|e| panic!("{}: {e}", rustc.display()));
+            assert!(estado.success(), "no compila el eco: {estado}");
+            let bytes = std::fs::read(&exe).unwrap_or_else(|e| panic!("{e}"));
+            let _ = std::fs::remove_dir_all(&dir);
+            bytes
+        })
+    }
+
+    /// Sirve `cuerpo` a cualquier GET en 127.0.0.1; devuelve la base.
+    fn servir(cuerpo: &'static [u8]) -> String {
+        let escucha = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
+        let puerto = escucha
+            .local_addr()
+            .unwrap_or_else(|e| panic!("{e}"))
+            .port();
+        std::thread::spawn(move || {
+            for mut s in escucha.incoming().flatten() {
+                let mut leido = Vec::new();
+                let mut trozo = [0u8; 4096];
+                while !leido.windows(4).any(|v| v == b"\r\n\r\n") {
+                    match s.read(&mut trozo) {
+                        Ok(0) | Err(_) => break,
+                        Ok(n) => leido.extend_from_slice(&trozo[..n]),
+                    }
+                }
+                let cabecera = format!(
+                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
+                    cuerpo.len()
+                );
+                let _ = s.write_all(cabecera.as_bytes());
+                let _ = s.write_all(cuerpo);
+            }
+        });
+        format!("http://127.0.0.1:{puerto}/")
+    }
+
+    /// Un plugin de ensayo: `bin/` con los dos lanzadores del repo,
+    /// `cli.lock` con `version` como linea de la version y el sha256 del eco
+    /// en todos los targets, [`LOCAL`] y `tmp` vacias para LOCALAPPDATA y
+    /// TEMP, y en `pwsh7` un `Microsoft.PowerShell.Utility` que no carga,
+    /// como el de pwsh 7 que la 5.1 hereda en PSModulePath: lo que se ejecute
+    /// con el PSModulePath de quien lanza no puede autocargar ese modulo. El
+    /// caso real (el modulo de la 7) lo prueba la CI de Windows, que corre
+    /// estas pruebas desde pwsh.
+    fn plugin(version: &str) -> PathBuf {
+        let raiz = temporal("plugin");
+        let bin = raiz.join("bin");
+        let utility = raiz.join("pwsh7").join("Microsoft.PowerShell.Utility");
+        for d in [&bin, &raiz.join(LOCAL), &raiz.join("tmp"), &utility] {
+            std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
+        }
+        for (nombre, texto) in [
+            (
+                "Microsoft.PowerShell.Utility.psd1",
+                "@{ ModuleVersion = '7.0.0.0'; RootModule = 'u.psm1'; \
+                 CmdletsToExport = @('Get-FileHash', 'Invoke-WebRequest', 'New-Object') }\n",
+            ),
+            ("u.psm1", "throw 'modulo de pwsh 7'\n"),
+        ] {
+            std::fs::write(utility.join(nombre), texto).unwrap_or_else(|e| panic!("{e}"));
+        }
+        for (ruta, nombre) in [(CMD, "tc2.cmd"), (PS1, "tc2.ps1")] {
+            std::fs::write(bin.join(nombre), leer_del_repo(ruta)).unwrap_or_else(|e| panic!("{e}"));
+        }
+        let hash = sha256::hex(eco());
+        let entradas: Vec<(String, String)> = TARGETS
+            .iter()
+            .map(|t| (t.fichero("2.0.0"), hash.clone()))
+            .collect();
+        let sumas = distribucion::sumas(&entradas).unwrap_or_else(|e| panic!("{e}"));
+        let lock = distribucion::cli_lock("v2.0.0", "2.0.0", &sumas)
+            .unwrap_or_else(|e| panic!("{e}"))
+            .replace("version: \"2.0.0\"", version);
+        std::fs::write(raiz.join("cli.lock"), lock).unwrap_or_else(|e| panic!("{e}"));
+        raiz
+    }
+
+    #[derive(Clone, Copy, Debug)]
+    enum Via {
+        Cmd,
+        Ps1,
+    }
+
+    /// La lista de carpetas de la variable `var` de las pruebas, con
+    /// `delante` la primera.
+    fn con_delante(var: &str, delante: Option<&Path>) -> std::ffi::OsString {
+        let mut dirs: Vec<PathBuf> = delante.into_iter().map(Path::to_path_buf).collect();
+        if let Some(lista) = std::env::var_os(var) {
+            dirs.extend(std::env::split_paths(&lista));
+        }
+        std::env::join_paths(dirs).unwrap_or_else(|e| panic!("{e}"))
+    }
+
+    /// Ejecuta el lanzador por `via` con `args` y "entrada" por la entrada;
+    /// devuelve el codigo, la salida y el error. Con `aparte`, esa carpeta
+    /// va la primera del PATH.
+    fn lanzar(
+        raiz: &Path,
+        via: Via,
+        args: &[&str],
+        base: &str,
+        aparte: Option<&Path>,
+    ) -> (Option<i32>, String, String) {
+        let bin = raiz.join("bin");
+        let mut orden = match via {
+            Via::Cmd => Command::new(bin.join("tc2.cmd")),
+            Via::Ps1 => {
+                let mut c = Command::new("powershell.exe");
+                c.args([
+                    "-NoProfile",
+                    "-NonInteractive",
+                    "-ExecutionPolicy",
+                    "Bypass",
+                    "-File",
+                ])
+                .arg(bin.join("tc2.ps1"));
+                c
+            }
+        };
+        let mut hijo = orden
+            .args(args)
+            .env("LOCALAPPDATA", raiz.join(LOCAL))
+            .env("TEMP", raiz.join("tmp"))
+            .env("TMP", raiz.join("tmp"))
+            .env("TC2_BASE_URL", base)
+            .env_remove("TC2_LANZADOR_RUTA")
+            .env("PATH", con_delante("PATH", aparte))
+            .env(
+                "PSModulePath",
+                con_delante("PSModulePath", Some(&raiz.join("pwsh7"))),
+            )
+            .stdin(Stdio::piped())
+            .stdout(Stdio::piped())
+            .stderr(Stdio::piped())
+            .spawn()
+            .unwrap_or_else(|e| panic!("{via:?}: {e}"));
+        if let Some(mut entrada) = hijo.stdin.take() {
+            let _ = entrada.write_all(b"entrada");
+        }
+        let salida = hijo.wait_with_output().unwrap_or_else(|e| panic!("{e}"));
+        (
+            salida.status.code(),
+            String::from_utf8_lossy(&salida.stdout).trim().to_owned(),
+            String::from_utf8_lossy(&salida.stderr).trim().to_owned(),
+        )
+    }
+
+    /// Q-MEN-1 de la ronda 1: por `tc2.cmd` (camino frio y caliente) y por
+    /// `tc2.ps1` (frio y caliente), los cinco argumentos llegan intactos,
+    /// con la entrada y el codigo de salida del binario. El frio deja en la
+    /// cache solo el binario y en TEMP nada.
+    #[test]
+    fn los_argumentos_llegan_intactos_por_los_lanzadores_de_windows() {
+        let base = servir(eco());
+        let raiz = plugin("version: \"2.0.0\"");
+        let cache = raiz
+            .join(LOCAL)
+            .join("taskcodetwo")
+            .join("cli")
+            .join("2.0.0");
+        for via in [Via::Cmd, Via::Ps1] {
+            let _ = std::fs::remove_dir_all(&cache);
+            for camino in ["frio", "caliente"] {
+                let (codigo, salida, error) = lanzar(&raiz, via, &RAROS, &base, None);
+                assert_eq!(
+                    (codigo, salida.as_str()),
+                    (Some(7), ESPERADO),
+                    "{via:?} {camino}: {error}"
+                );
+                assert_eq!(ficheros(&cache), ["tc2.exe"], "{via:?} {camino}");
+                assert!(ficheros(&raiz.join("tmp")).is_empty(), "{via:?} {camino}");
+            }
+        }
+        let _ = std::fs::remove_dir_all(&raiz);
+    }
+
+    /// Sin el binario en la cache, la status line no descarga y usa el
+    /// `tc2.exe` aparte compatible que elige `tc2.ps1`: `tc2.cmd` lo ejecuta
+    /// por la ruta que este le deja en TC2_LANZADOR_RUTA, con sus
+    /// argumentos, y no queda nada en TEMP ni en la cache.
+    #[test]
+    fn tc2_cmd_ejecuta_el_tc2_aparte_que_elige_tc2_ps1() {
+        let raiz = plugin("version: \"2.0.0\"");
+        let aparte = raiz.join("aparte");
+        std::fs::create_dir_all(&aparte).unwrap_or_else(|e| panic!("{e}"));
+        std::fs::write(aparte.join("tc2.exe"), eco()).unwrap_or_else(|e| panic!("{e}"));
+        let (codigo, salida, error) = lanzar(
+            &raiz,
+            Via::Cmd,
+            &["estado", "--stdin"],
+            "http://127.0.0.1:1/",
+            Some(&aparte),
+        );
+        assert_eq!(
+            (codigo, salida.as_str()),
+            (Some(7), "n=2 [estado] [--stdin] entrada=[entrada]"),
+            "{error}"
+        );
+        assert!(ficheros(&raiz.join("tmp")).is_empty());
+        assert!(ficheros(&raiz.join(LOCAL)).is_empty());
+        let _ = std::fs::remove_dir_all(&raiz);
+    }
+
+    /// R-MEN-3 / Q-MEN-4 de la ronda 1: una version de `cli.lock` con `"`,
+    /// `&`, `%` o `!` no rompe `tc2.cmd` ni se ejecuta: delega en `tc2.ps1`,
+    /// que sale con 3 y el arreglo.
+    #[test]
+    fn tc2_cmd_con_una_version_rara_delega_en_tc2_ps1() {
+        for version in [
+            "version: \"2.0.0\" & echo INYECTADO & rem \"",
+            "version: \"9.9.9\" & echo INYECTADO",
+            "version: \"2.0.0&echo INYECTADO\"",
+            "version: \"2.0.0%PATH%\"",
+            "version: \"2.0.0!PATH!\"",
+        ] {
+            let raiz = plugin(version);
+            let (codigo, salida, error) =
+                lanzar(&raiz, Via::Cmd, &["version"], "http://127.0.0.1:1/", None);
+            assert_eq!(codigo, Some(3), "{version}: {salida} {error}");
+            assert!(
+                error.contains("cli.lock trae una version que no vale"),
+                "{version}: {error}"
+            );
+            assert!(salida.is_empty(), "{version}: {salida}");
+            let _ = std::fs::remove_dir_all(&raiz);
+        }
+    }
+}
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index d195885..76c34bc 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -794,12 +794,7 @@ fn lint_gitlab(texto: &str) -> Vec<String> {
 // --- Pruebas -------------------------------------------------------------------
 
 fn leer(relativa: &str) -> String {
-    let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
-        .join("..")
-        .join(relativa);
-    let texto =
-        std::fs::read_to_string(&ruta).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
-    sin_crlf(&texto)
+    sin_crlf(&crate::instaladores::leer_del_repo(relativa))
 }
 
 /// Fines de linea LF, con independencia de `core.autocrlf` en el clon.
````

## Excluido del diff (11 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 68c163bd8a991a72c346bd3d964eabdfea5797d2..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-114/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-114/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-114/planificacion/brainstorm/peticion-unificador-1.md              |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-114/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-114/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-114/planificacion/plan-final.md                                    |    0
 tareas/03-en-revision/TASK-114/revision/informe-revision-1-code-quality-reviewer.md                            |  104 ++++++++
 tareas/03-en-revision/TASK-114/revision/informe-revision-1-rust-wasm-reviewer.md                               |  118 +++++++++
 tareas/03-en-revision/TASK-114/revision/peticion-revision-1-code-quality-reviewer.md                           | 1132 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-114/revision/peticion-revision-1-rust-wasm-reviewer.md                              |  950 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-114/tarea.md                                                       |   60 ++++-
 11 files changed, 2362 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Get` (xtask/src/lanzadores.rs:495) ~ `get` (xtask/src/workflows.rs:54)
- `ficheros` (xtask/src/lanzadores.rs:532) ~ `fichero` (crates/distribucion/src/lib.rs:142), `Fichero` (crates/tc2/src/confianza/cierre.rs:34), `fichero` (crates/tc2/src/lectura.rs:149) y 1 mas
- `servir` (xtask/src/lanzadores.rs:607) ~ `servir` (crates/tc2/tests/actualizar_cli.rs:78), `servir` (crates/tc2/tests/comun/adaptadores.rs:65), `servir` (crates/tc2/tests/doctor.rs:280)
- `plugin` (xtask/src/lanzadores.rs:642) ~ `Plugin` (crates/tc2/src/inventario.rs:135), `plugin` (crates/tc2/src/inventario.rs:193), `plugin` (crates/tc2/src/recursos.rs:360) y 3 mas
- `lanzar` (xtask/src/lanzadores.rs:694) ~ `lanzar` (crates/tc2/src/git/puerto.rs:539), `lanzar` (crates/tc2/src/plan/plantillas.rs:62), `lanzar` (crates/tc2/src/verificacion/ejecutar.rs:302) y 4 mas

