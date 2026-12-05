# fuzz_paridad.ps1 — Paridad VM vs nativo con tolerancia a no-determinismo (v3.5.43)
# Uso: pwsh scripts/fuzz_paridad.ps1 [archivos.nv...]
#
# v3.5.43 (run171/172, exit143 a ~180s):
#  - Archivos >80KB se OMITEN: parser_bench.nv (107KB) compila con gcc -O3
#    -flto durante minutos y su binario nativo pica ~1.3GB de RSS (arena de
#    strings sin reclaim en el camino caliente) → en el runner compartido el
#    OOM dispara el apagado del step (SIGTERM → exit143). Su paridad se
#    valida en local con este mismo script.
#  - Progreso por archivo vía ::notice (los logs de job requieren admin;
#    las anotaciones se leen vía API check-runs/.../annotations).
param([string[]]$Files)
if (-not $Files -or $Files.Count -eq 0) { $Files = Get-ChildItem "$PSScriptRoot\..\fuzz\*.nv" | ForEach-Object { $_.FullName } }
$reglas = @(
    @{ re = 'coro_\d+';                 sub = 'coro_N' },      # ids de corutina
    @{ re = '\d{10,}';                  sub = '<EPOCH>' },     # timestamps unix
    @{ re = '\d+\.\d+(ms|s|µs)';        sub = '<DUR>' },       # duraciones
    @{ re = '(?m)^pid=\d+$';            sub = 'pid=N' },       # pids FFI
    @{ re = '0x[0-9a-fA-F]{8}';         sub = '<PTR>' }        # punteros ffi
)
function Normaliza($s) {
    foreach ($r in $reglas) { $s = $s -replace $r.re, $r.sub }
    return ($s -split "`r?`n" | Where-Object { $_.Trim() -ne "" })
}
function Notice($msg) {
    Write-Host "::notice title=parity::$msg"
}
$par = 0; $dif = 0; $falla = 0; $omit = 0
$total = $Files.Count
$idx = 0
foreach ($f in $Files) {
    $idx++
    $leaf = Split-Path -Leaf $f
    if ((Get-Item $f).Length -gt 80KB) {
        $kb = [math]::Round((Get-Item $f).Length / 1KB)
        Notice "$idx/$total OMITIDO $leaf (${kb}KB) — LTO + RSS>1GB nativo"
        $omit++
        continue
    }
    Notice "$idx/$total $leaf"
    $vmOut   = & cargo run --quiet --bin lumen -- run $f 2>&1
    $dir  = [IO.Path]::GetDirectoryName($f)
    $base = Join-Path $dir ([IO.Path]::GetFileNameWithoutExtension($f))
    cargo run --quiet --bin lumen -- build --native $f 2>&1
    # v3.5.41: en Linux `build --native` produce el binario SIN extensión .exe
    $tmpExe = if (Test-Path "$base.exe") { "$base.exe" } elseif (Test-Path $base) { "$base" } else { $null }
    if (-not $tmpExe) { Write-Host "FALLA-COMPILA $f"; $falla++; continue }
    $cOut = & $tmpExe 2>&1
    $v = @(Normaliza ($vmOut -join "`n"))
    $nv = @(Normaliza ($cOut -join "`n"))
    $diff = Compare-Object $v $nv
    if (-not $diff) { Write-Host "PAR  $leaf"; $par++ }
    else { Write-Host "DIF  $leaf"; $diff | ForEach-Object { "   {0} {1}" -f $_.SideIndicator, $_.InputObject }; $dif++ }
}
$resumen = "RESUMEN: PAR=$par DIF=$dif FALLA=$falla OMITIDO=$omit"
Write-Host "── $resumen ──"
Notice $resumen
