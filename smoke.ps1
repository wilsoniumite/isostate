# Does it work at all? Builds the program and runs the smoke tests, with a line for each that
# says whether it passed. A few minutes at the most once it is built. Nothing here asks how the
# economy fares. The same tests run under `cargo test --release`.
#
#   .\smoke.ps1             all of them
#   .\smoke.ps1 picture     those with this word in their name
param([string]$Only = "")
Set-Location $PSScriptRoot
$into = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
New-Item -ItemType Directory -Force $into | Out-Null
$log = Join-Path $into "smoke-build.log"
$begun = Get-Date
# Through cmd, because Windows PowerShell takes every line on the second stream for an error.
cmd /c "cargo build --release -p app > `"$log`" 2>&1"
if ($LASTEXITCODE -ne 0) {
    Write-Output "FAILED  the program does not build:"
    Select-String -Path $log -Pattern '^error' -Context 0, 12 | Select-Object -First 5 | ForEach-Object { $_.Line; $_.Context.PostContext }
    exit 1
}
Write-Output ("passed  {0,5:0} s  the program builds" -f ((Get-Date) - $begun).TotalSeconds)
$run = Join-Path $into "release\iso-run.exe"
$told = Join-Path $into "smoke.log"
$what = if ($Only) { "--only `"$Only`"" } else { "--all" }
cmd /c "`"$run`" check $what 2> `"$told`""
exit $LASTEXITCODE
