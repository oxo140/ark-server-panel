param([Parameter(Mandatory=$true)][string]$DataDir)
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$log=Join-Path $DataDir 'junie-install.log'
try {
    'Installation officielle Junie CLI pour le compte Windows du panneau.' | Set-Content -LiteralPath $log -Encoding UTF8
    Invoke-Expression (Invoke-RestMethod 'https://junie.jetbrains.com/install.ps1') *>> $log
    'Installation terminee. Connecter le compte dans ARK Server Panel.' | Add-Content -LiteralPath $log -Encoding UTF8
} catch {
    $_.Exception.Message | Add-Content -LiteralPath $log -Encoding UTF8
    exit 1
}
