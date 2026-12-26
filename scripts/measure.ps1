# Mede inicialização, memória e CPU no Windows.
# Uso: powershell -ExecutionPolicy Bypass -File measure.ps1 -Exe "C:\caminho\limiar.exe"
param(
    [Parameter(Mandatory)][string]$Exe,
    [int]$Runs = 5,
    [int]$IdleSeconds = 15
)
$ErrorActionPreference = 'Stop'

# O app e os processos do WebView2 abertos por ele.
function Get-Tree([int]$Id) {
    $Id
    Get-CimInstance Win32_Process -Filter "ParentProcessId=$Id" | ForEach-Object { Get-Tree $_.ProcessId }
}
function Get-Usage([int]$Id) {
    $all = Get-Tree $Id | ForEach-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue }
    [pscustomobject]@{
        Cpu    = ($all | ForEach-Object { $_.TotalProcessorTime.TotalSeconds } | Measure-Object -Sum).Sum
        Memory = ($all | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
    }
}

$log = New-TemporaryFile
try {
    foreach ($run in 1..$Runs) {
        $app = Start-Process $Exe -PassThru -RedirectStandardOutput $log
        try {
            $line = $null
            foreach ($i in 1..100) {
                $line = Select-String -Path $log -Pattern 'startup_ms=\d+' | Select-Object -First 1
                if ($line) { break }
                Start-Sleep -Milliseconds 100
            }
            if (-not $line) { throw 'A janela não ficou pronta em 10 s.' }
            $line.Line
            if ($run -eq $Runs) {
                Start-Sleep 5
                $before = Get-Usage $app.Id
                Start-Sleep $IdleSeconds
                $after = Get-Usage $app.Id
                'cpu_ociosa_pct={0:N2}' -f (($after.Cpu - $before.Cpu) / $IdleSeconds * 100)
                'memoria_privada_mb={0:N0}' -f $after.Memory
            }
        }
        finally {
            Stop-Process -Id $app.Id -ErrorAction SilentlyContinue
            $app.WaitForExit()
        }
    }
}
finally { Remove-Item $log -ErrorAction SilentlyContinue }
