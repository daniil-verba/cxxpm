[CmdletBinding()]
param(
    [switch]$Uninstall,
    [string]$CxxpmHome = $(if ($env:CXXPM_HOME) { $env:CXXPM_HOME } else { Join-Path $HOME ".cxxpm" })
)

$ErrorActionPreference = "Stop"
$BinDir = Join-Path $CxxpmHome "bin"
$BinaryName = "cxxpm.exe"
$TargetPath = Join-Path $BinDir $BinaryName
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path

function Remove-FromUserPath {
    param([string]$Directory)

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ([string]::IsNullOrEmpty($userPath)) {
        return
    }

    $comparisonDirectory = $Directory.TrimEnd('\')
    $parts = $userPath -split ';' | Where-Object {
        $_ -and $_.TrimEnd('\') -ne $comparisonDirectory
    }
    [Environment]::SetEnvironmentVariable("Path", ($parts -join ';'), "User")
}

if ($Uninstall) {
    Write-Host "--> Uninstalling cxxpm..."
    if (Test-Path $TargetPath) {
        Remove-Item -Force $TargetPath
    }
    Remove-FromUserPath -Directory $BinDir

    if ((Test-Path $BinDir) -and -not (Get-ChildItem -Force $BinDir)) {
        Remove-Item -Force $BinDir
    }
    Write-Host "--> cxxpm has been removed. Open a new terminal to refresh PATH."
    return
}

if (-not (Test-Path (Join-Path $ScriptDir "Cargo.toml"))) {
    throw "Cargo.toml not found in '$ScriptDir'. Run install.ps1 from the repository."
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "'cargo' is not installed. Install Rust from https://rustup.rs and try again."
}

Write-Host "--> Building cxxpm in release mode..."
Push-Location $ScriptDir
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed"
    }
} finally {
    Pop-Location
}

$SourceBinary = Join-Path $ScriptDir "target\release\$BinaryName"
if (-not (Test-Path $SourceBinary)) {
    throw "Built binary '$SourceBinary' not found."
}

Write-Host "--> Installing cxxpm to $TargetPath..."
New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
Copy-Item -Force $SourceBinary $TargetPath

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
$comparisonDirectory = $BinDir.TrimEnd('\')
$parts = @()
if (-not [string]::IsNullOrEmpty($userPath)) {
    $parts = @($userPath -split ';' | Where-Object {
        $_ -and $_.TrimEnd('\') -ne $comparisonDirectory
    })
}

if ($parts -notcontains $BinDir) {
    $newUserPath = (@($BinDir) + $parts) -join ';'
    [Environment]::SetEnvironmentVariable("Path", $newUserPath, "User")
    Write-Host "--> Added $BinDir to the user PATH."
}

$env:Path = "$BinDir;$env:Path"

Write-Host "--> Success! cxxpm installed to $TargetPath"
Write-Host "Open a new terminal (or run cxxpm --version in this one) to use cxxpm."
