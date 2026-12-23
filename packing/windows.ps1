<#
Makes a folder and a zip of the game to hand to somebody with Windows.

    powershell -ExecutionPolicy Bypass -File packing\windows.ps1 [-Planets] [-NoBuild]

-Planets   makes the ten ready planets as well, so that a first game begins in seconds. They take
           a quarter of an hour and add about 2.6 GB.
-NoBuild   takes the program as it was built last.
Needs Rust and Python 3. Everything lands in target\packed.
#>
param([switch]$Planets, [switch]$NoBuild)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Windows has a `python3` of its own that only opens the shop, so each is asked whether it works.
$python = 'python', 'python3', 'py' | Where-Object { try { & $_ -c 'import sys; sys.exit(sys.version_info[0] != 3)' 2>$null; $LASTEXITCODE -eq 0 } catch { $false } } | Select-Object -First 1
if (-not $python) { throw 'Python 3 is not there.' }

if (-not $NoBuild) {
    cargo build --release --locked -p app
    if ($LASTEXITCODE -ne 0) { throw 'The program does not build.' }
}
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$from = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$name = "Isolated State $version for Windows"
$to = Join-Path $from "packed\$name"
if (Test-Path -LiteralPath $to) { throw "There is a folder $to already. Move it away first: this script throws nothing away." }
New-Item -ItemType Directory -Path $to | Out-Null

Copy-Item (Join-Path $from 'release\isolated-state.exe') $to
Copy-Item 'packing\READ-ME.txt' $to
& $python 'packing\licences.py' $to 'x86_64-pc-windows-msvc'
if ($LASTEXITCODE -ne 0) { throw 'A licence is missing.' }
if ($Planets) {
    & (Join-Path $from 'release\iso-run.exe') ready --to $to
    if ($LASTEXITCODE -ne 0) { throw 'The planets could not be made.' }
}

$zip = "$to.zip"
if (Test-Path -LiteralPath $zip) { throw "There is a file $zip already. Move it away first." }
Compress-Archive -LiteralPath $to -DestinationPath $zip
Write-Host "Packed: $zip"
