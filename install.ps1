# GeoLab 1-Line Installer for Windows (x64 PowerShell)
# Usage: irm https://fcharles-wy.github.io/vloc/install.ps1 | iex
$ErrorActionPreference = "Stop"

$Repo = "FCharles-Wy/vloc"
$Archive = "geolab-windows-x64.tar.gz"
$Url = "https://github.com/$Repo/releases/latest/download/$Archive"
$InstallDir = Join-Path $HOME ".geolab\bin"

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$TmpArchive = Join-Path $env:TEMP $Archive

Write-Host "==> Downloading GeoLab (windows-x64) from GitHub Releases..."
Invoke-WebRequest -Uri $Url -OutFile $TmpArchive

Write-Host "==> Extracting geolab.exe..."
tar -xzf $TmpArchive -C $InstallDir
Remove-Item -Force $TmpArchive -ErrorAction SilentlyContinue

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$InstallDir;$UserPath", "User")
    $env:Path = "$InstallDir;$env:Path"
}

Write-Host ""
Write-Host "GeoLab installed to: $InstallDir\geolab.exe"
Write-Host "Run 'geolab studio --open' to launch the LBS QA workbench."
