# Installs elume from GitHub Releases into ~\.elume\bin and adds it to the user PATH.
# Usage: irm https://raw.githubusercontent.com/elainable/elume/main/install.ps1 | iex
# A version can be given: $env:ELUME_VERSION = "v0.1.0"; irm ... | iex
$ErrorActionPreference = "Stop"

$target = "x86_64-pc-windows-msvc"
$url = if ($env:ELUME_VERSION) {
    "https://github.com/elainable/elume/releases/download/$env:ELUME_VERSION/elume-$target.zip"
} else {
    "https://github.com/elainable/elume/releases/latest/download/elume-$target.zip"
}

$bin = Join-Path $HOME ".elume\bin"
$zip = Join-Path $env:TEMP "elume-$target.zip"
New-Item -ItemType Directory -Force $bin | Out-Null
Invoke-WebRequest $url -OutFile $zip
Expand-Archive $zip $bin -Force
Remove-Item $zip
Write-Host "installed $bin\elume.exe"

$path = [Environment]::GetEnvironmentVariable("Path", "User")
if (($path -split ";") -notcontains $bin) {
    [Environment]::SetEnvironmentVariable("Path", "$bin;$path", "User")
    Write-Host "added $bin to PATH, restart the terminal"
}
