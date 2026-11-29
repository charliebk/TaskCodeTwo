# Lanzador del plugin TaskCodeTwo para Windows (TASK-114, F2-12b; ADR F1-14,
# puntos 4 y 5). Lo llama tc2.cmd (y el sh de Git en Windows) cuando el
# binario no esta en la cache; tambien vale solo:
#   powershell -NoProfile -ExecutionPolicy Bypass -File tc2.ps1 <argumentos>
#
# Ejecuta, con los mismos argumentos y el mismo codigo de salida, el tc2.exe de
# la version que fija ..\cli.lock, desde
# %LOCALAPPDATA%\taskcodetwo\cli\<version>\tc2.exe. Los argumentos se pasan
# con una linea escapada a mano (Invoke-Tc2): la 5.1, con &, pierde las
# comillas de dentro y los argumentos vacios.
#
# Con TC2_LANZADOR_RUTA (el modo de tc2.cmd) no ejecuta nada: deja el binario
# y escribe su ruta en ese fichero; tc2.cmd lo ejecuta con %*.
#
# Si no esta en la cache:
#
# - lo baja de `base_url` a un temporal con el pid junto al destino, comprueba
#   el sha256 de cli.lock y solo entonces lo renombra: el nombre final siempre
#   es un binario comprobado. Si el hash no casa, sale con 3 y no guarda nada;
#   si el renombrado falla porque otro lanzador ya lo dejo, se comprueba el
#   que hay y vale;
# - la status line (`tc2 estado --stdin`) no descarga (D2): usa un tc2.exe
#   aparte compatible o falla rapido con el arreglo;
# - si no se pudo bajar, un tc2.exe instalado aparte (el primero del PATH) se
#   usa si `tc2 compatible --protocolo A-B` lo acepta; si no, sale con el
#   codigo y el arreglo de `compatible` (D1). Sin ninguno, sale con 4.
#
# Get-Descarga, Get-AliasP12, Assert-BaseUrl y Get-Sha256 son copia literal
# de instalar/install.ps1: xtask exige que sean iguales byte a byte.
#
# TC2_BASE_URL, solo para ensayos (https, o http a 127.0.0.1 o localhost):
# cambia de donde se baja el binario, nunca el hash ni la ruta de cli.lock.
#
# Codigo de salida: el de tc2; 3 precondicion (cli.lock, sistema, hash o
# protocolo); 4 sin red y sin un tc2 compatible.

# El tc2.exe que hay que ejecutar ({Exe}) o, si no hay ninguno, el codigo con
# el que se sale ({Codigo}). Los fallos de precondicion se lanzan con throw.
function Get-Tc2Lanzador([string[]]$argumentos) {
    Set-StrictMode -Version 2.0
    $ErrorActionPreference = 'Stop'
    # Sin barra de progreso, Invoke-WebRequest de la 5.1 es mucho mas rapido.
    $ProgressPreference = 'SilentlyContinue'
    $repo = 'charliebk/TaskCodeTwo'

    function Fallo([string]$problema, [string]$arreglo) {
        throw "tc2-lanzador: ERROR: $problema`ntc2-lanzador: arreglo: $arreglo"
    }

    # --- Copias de instalar/install.ps1 --------------------------------------

    function Get-Descarga([string]$url, [string]$fichero) {
        for ($intento = 1; $intento -le 3; $intento++) {
            try {
                Invoke-WebRequest -Uri $url -OutFile $fichero -UseBasicParsing
                return
            } catch {
                if ($intento -eq 3) {
                    Fallo "no se pudo bajar $url ($($_.Exception.Message))" "comprueba la version en https://github.com/$repo/releases, la conexion y el proxy"
                }
                Start-Sleep -Seconds 2
            }
        }
    }

    function Get-AliasP12 {
        # El valor nativo del registro: una PowerShell x64 emulada en un
        # Windows ARM64 baja igualmente el binario arm64.
        $clave = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
        $nativa = (Get-ItemProperty -Path $clave -Name PROCESSOR_ARCHITECTURE).PROCESSOR_ARCHITECTURE
        switch ($nativa) {
            'AMD64' { return 'win-x64' }
            'ARM64' { return 'win-arm64' }
            default { Fallo "arquitectura no soportada: $nativa" 'tc2 se publica para Windows en x64 y arm64' }
        }
    }

    function Assert-BaseUrl([string]$url) {
        if ($url -match '@' -or $url -notmatch '^(https://|http://(127\.0\.0\.1|localhost)(:|/))') {
            Fallo "TC2_BASE_URL tiene que ser https, o http a 127.0.0.1 o localhost: $url" 'corrige TC2_BASE_URL o quitala'
        }
    }

    function Get-Sha256([string]$fichero) {
        $suma = "$((Get-FileHash -LiteralPath $fichero -Algorithm SHA256 -ErrorAction Stop).Hash)".ToLowerInvariant()
        if ($suma -cnotmatch '^[0-9a-f]{64}$') {
            Fallo "la suma de $fichero no es un sha256: '$suma'" 'repite; si sigue, comprueba PowerShell (Get-FileHash)'
        }
        return $suma
    }

    # --- Propias del lanzador ------------------------------------------------

    # Los campos de cli.lock de las lineas con la forma que escribe
    # `cargo xtask cli-lock` (distribucion::cli_lock); lo que no esta queda
    # vacio. ReadAllLines parte tambien en CRLF: el \r nunca entra.
    function Read-CliLock([string]$ruta, [string]$alias) {
        $lock = @{ formato = ''; version = ''; protocolo = ''; base = ''; fichero = ''; sha256 = '' }
        $target = '^  ' + [regex]::Escape($alias) + ': \{fichero: "([^"]*)", sha256: "([^"]*)"\}$'
        foreach ($l in [IO.File]::ReadAllLines($ruta)) {
            if ($l -cmatch '^formato: ([0-9]+)$') {
                $lock.formato = $Matches[1]
            } elseif ($l -cmatch '^version: "([^"]*)"$') {
                $lock.version = $Matches[1]
            } elseif ($l -cmatch '^protocolo: \[([0-9]+), ([0-9]+)\]$') {
                $lock.protocolo = $Matches[1] + '-' + $Matches[2]
            } elseif ($l -cmatch '^base_url: "([^"]*)"$') {
                $lock.base = $Matches[1]
            } elseif ($alias -and $l -cmatch $target) {
                $lock.fichero = $Matches[1]
                $lock.sha256 = $Matches[2]
            }
        }
        return $lock
    }

    # La regla de distribucion::version_valida: X.Y.Z o X.Y.Z-sufijo, cada
    # numero de 1 a 9 cifras y el sufijo de alfanumericos, . y -. xtask la
    # compara con la de Rust caso a caso.
    function Test-VersionValida([string]$v) {
        return $v -cmatch '^[0-9]{1,9}\.[0-9]{1,9}\.[0-9]{1,9}(-[0-9A-Za-z.-]+)?$'
    }

    # El primer tc2.exe del PATH fuera de la carpeta de este lanzador. Si
    # `compatible --protocolo` acepta el rango de cli.lock, {Exe}; si no,
    # {Codigo} de `compatible`, con su linea y su arreglo en stderr. $null si
    # no hay ninguno. Solo se busca tc2.exe: los lanzadores son .cmd y .ps1.
    function Use-Aparte([string]$rango) {
        $propio = $PSScriptRoot.TrimEnd('\')
        foreach ($d in @($env:Path -split ';')) {
            if (-not $d -or $d.TrimEnd('\') -ieq $propio) {
                continue
            }
            try {
                $exe = Join-Path $d 'tc2.exe'
                $hay = Test-Path -LiteralPath $exe -PathType Leaf
            } catch {
                continue
            }
            if (-not $hay) {
                continue
            }
            $ErrorActionPreference = 'Continue'
            & $exe compatible --protocolo $rango 2>&1 | ForEach-Object { [Console]::Error.WriteLine("$_") }
            $codigo = $LASTEXITCODE
            $ErrorActionPreference = 'Stop'
            if ($codigo -ne 0) {
                return @{ Exe = $null; Codigo = $codigo }
            }
            return @{ Exe = $exe; Codigo = 0 }
        }
        return $null
    }

    # Baja $url a un temporal con el pid junto a $final, comprueba el sha256 y
    # solo entonces lo renombra a $final, que asi siempre es un binario
    # comprobado. Devuelve el error de la descarga si no se pudo bajar y $null
    # si el binario quedo; si el hash no casa, Fallo. Si el renombrado falla
    # pero $final ya es el bueno (otro lanzador a la vez), vale.
    function Install-EnCache([string]$url, [string]$sha256, [string]$final) {
        $dir = Split-Path -Parent $final
        $tmp = Join-Path $dir ".tc2-$(Split-Path -Leaf $dir)-$PID.descarga"
        try {
            try {
                Get-Descarga $url $tmp
            } catch {
                return $_.Exception.Message
            }
            $real = Get-Sha256 $tmp
            if ($real -cne $sha256) {
                Fallo "el sha256 de $url ($real) no casa con cli.lock ($sha256); no se ha guardado nada" "repite; si sigue, avisa en https://github.com/$repo/issues"
            }
            try {
                Move-Item -LiteralPath $tmp -Destination $final
            } catch {
                $hay = Test-Path -LiteralPath $final -PathType Leaf
                if (-not ($hay -and (Get-Sha256 $final) -ceq $sha256)) {
                    Fallo "no se pudo dejar el binario en $final ($($_.Exception.Message))" "comprueba el permiso de escritura en $dir y repite"
                }
            }
        } finally {
            Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
        }
        return $null
    }

    $reinstalar = 'reinstala el plugin taskcodetwo con /plugin en Claude Code'
    $rutaLock = Join-Path $PSScriptRoot '..\cli.lock'
    if (-not (Test-Path -LiteralPath $rutaLock -PathType Leaf)) {
        Fallo "no hay cli.lock junto al lanzador ($rutaLock)" $reinstalar
    }
    $lock = Read-CliLock $rutaLock ''
    if ($lock.formato -cne '1') {
        Fallo "cli.lock tiene formato '$($lock.formato)' y este lanzador lee el 1" 'actualiza el plugin taskcodetwo con /plugin en Claude Code'
    }
    if (-not (Test-VersionValida $lock.version)) {
        Fallo "cli.lock trae una version que no vale: '$($lock.version)'" $reinstalar
    }
    if (-not $env:LOCALAPPDATA) {
        Fallo 'no hay LOCALAPPDATA' 'abre la sesion con tu usuario de Windows'
    }
    $cache = Join-Path $env:LOCALAPPDATA "taskcodetwo\cli\$($lock.version)"
    $final = Join-Path $cache 'tc2.exe'
    if (Test-Path -LiteralPath $final -PathType Leaf) {
        return @{ Exe = $final; Codigo = 0 }
    }
    if ($lock.protocolo -cnotmatch '^[0-9]+-[0-9]+$') {
        Fallo "cli.lock trae un protocolo que no vale: '$($lock.protocolo)'" $reinstalar
    }

    # D2: la status line no descarga.
    if ($argumentos.Count -eq 2 -and $argumentos[0] -ceq 'estado' -and $argumentos[1] -ceq '--stdin') {
        $r = Use-Aparte $lock.protocolo
        if ($r) {
            return $r
        }
        Fallo "tc2 $($lock.version) no esta en la cache ($final) y la status line no lo descarga" "lo baja la primera orden de tc2 que no sea la status line; por ejemplo: & '$PSCommandPath' version"
    }

    $alias = Get-AliasP12
    $lock = Read-CliLock $rutaLock $alias
    if ($lock.fichero -cne "tc2-$($lock.version)-$alias.exe") {
        Fallo "cli.lock no trae el binario de $alias (fichero '$($lock.fichero)')" 'actualiza el plugin taskcodetwo con /plugin en Claude Code'
    }
    if ($lock.sha256 -cnotmatch '^[0-9a-f]{64}$') {
        Fallo "cli.lock trae un sha256 que no vale para ${alias}: '$($lock.sha256)'" $reinstalar
    }
    if ($env:TC2_BASE_URL) {
        Assert-BaseUrl $env:TC2_BASE_URL
        $base = $env:TC2_BASE_URL
    } else {
        if ($lock.base.Contains('@') -or -not $lock.base.StartsWith('https://')) {
            Fallo "cli.lock trae una base_url que no es https o lleva @: '$($lock.base)'" $reinstalar
        }
        $base = $lock.base
    }
    $url = $base.TrimEnd('/') + '/' + $lock.fichero
    # La 5.1 no ofrece TLS 1.2 por defecto en todos los sistemas.
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    New-Item -ItemType Directory -Force -Path $cache | Out-Null
    $sinRed = Install-EnCache $url $lock.sha256 $final
    if ($sinRed) {
        $r = Use-Aparte $lock.protocolo
        if ($r) {
            return $r
        }
        [Console]::Error.WriteLine($sinRed)
        [Console]::Error.WriteLine("tc2-lanzador: ERROR: no se pudo bajar $url y no hay un tc2.exe compatible en el PATH")
        [Console]::Error.WriteLine("tc2-lanzador: arreglo: comprueba la conexion y repite, o baja ese fichero a mano y dejalo como $final")
        return @{ Exe = $null; Codigo = 4 }
    }
    return @{ Exe = $final; Codigo = 0 }
}

# La linea de argumentos que CommandLineToArgvW (y el arranque de tc2) parte
# en $argumentos tal cual: entre comillas lo que este vacio o lleve blancos
# o comillas, \" por cada comilla y dobladas las barras que van antes de una
# comilla. Inicia tc2 sin redirigir nada (hereda stdin, stdout y stderr) y
# devuelve su codigo de salida.
function Invoke-Tc2([string]$exe, [string[]]$argumentos) {
    $partes = foreach ($a in $argumentos) {
        if ($a -cmatch '^[^\s"]+\z') {
            $a
        } else {
            '"' + ($a -replace '(\\*)"', '$1$1\"' -replace '(\\+)$', '$1$1') + '"'
        }
    }
    # Sin cmdlets: aqui PSModulePath ya es el de quien lanzo esto.
    $info = [System.Diagnostics.ProcessStartInfo]::new()
    $info.FileName = $exe
    $info.Arguments = $partes -join ' '
    $info.UseShellExecute = $false
    $proceso = [System.Diagnostics.Process]::Start($info)
    $proceso.WaitForExit()
    return $proceso.ExitCode
}

# Lanzada desde una sesion de pwsh 7, PSModulePath trae primero los modulos
# de la 7, que la 5.1 no carga (Get-FileHash no se reconoce). Mientras se
# elige el binario, solo los de serie de esta PowerShell; tc2 recibe el
# PSModulePath de antes.
$psModulePath = $env:PSModulePath
$env:PSModulePath = "$PSHOME\Modules"
try {
    $tc2 = Get-Tc2Lanzador $args
} catch {
    [Console]::Error.WriteLine("$($_.Exception.Message)")
    exit 3
} finally {
    $env:PSModulePath = $psModulePath
}
if (-not $tc2.Exe) {
    exit $tc2.Codigo
}
if ($env:TC2_LANZADOR_RUTA) {
    # En la pagina de codigos de la consola, que es con la que lee set /p.
    [IO.File]::WriteAllBytes($env:TC2_LANZADOR_RUTA, [Console]::OutputEncoding.GetBytes($tc2.Exe))
    exit 0
}
exit (Invoke-Tc2 $tc2.Exe $args)
