$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot\..\.."
cargo build --locked --release -p rayobar-app -p rayobar-indexerd
if ($LASTEXITCODE) { exit $LASTEXITCODE }
New-Item -ItemType Directory -Path dist -Force | Out-Null
$nsis = Get-Command makensis.exe -ErrorAction SilentlyContinue
if ($nsis) { $compiler = $nsis.Source }
else { $compiler = "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
& $compiler packaging\windows\rayobar.nsi
exit $LASTEXITCODE
