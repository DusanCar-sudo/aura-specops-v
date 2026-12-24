# Install ZEROFRAME for the current user on Windows: binary, helpers, skills, shortcut.
#
#   powershell -ExecutionPolicy Bypass -File scripts\install.ps1            # build release + install
#   powershell -ExecutionPolicy Bypass -File scripts\install.ps1 -NoBuild   # install whatever is already built
#
# Mirrors scripts/install.sh: same layout, same error behavior.
param(
    [switch]$NoBuild,
    [switch]$NoShortcut
)

$ErrorActionPreference = "Stop"

$repo = Split-Path -Parent $PSScriptRoot
$binDir = Join-Path $env:LOCALAPPDATA "Programs\zeroframe"
$skillsDir = Join-Path $env:LOCALAPPDATA "zeroframe\skills"

if (-not $NoBuild) {
    Write-Host "building release..."
    cargo build --locked --release --manifest-path (Join-Path $repo "Cargo.toml") -p harness-app
    if ($LASTEXITCODE -ne 0) {
        Write-Error "cargo build failed with exit code $LASTEXITCODE"
        exit $LASTEXITCODE
    }
}

$binary = Join-Path $repo "target\release\zeroframe.exe"
if (-not (Test-Path $binary)) {
    Write-Error "zeroframe.exe not found at $binary - run without -NoBuild first"
    exit 1
}

New-Item -ItemType Directory -Force -Path $binDir | Out-Null
New-Item -ItemType Directory -Force -Path $skillsDir | Out-Null

Copy-Item -Force $binary (Join-Path $binDir "zeroframe.exe")

$mcpHelpers = @(
    @{ Source = "aura_gamedev_mcp.py";  Target = "zeroframe-gamedev.py" },
    @{ Source = "aura_unity_mcp.py";    Target = "zeroframe-unity.py" },
    @{ Source = "aura_blender_mcp.py";  Target = "zeroframe-blender.py" }
)
foreach ($h in $mcpHelpers) {
    $src = Join-Path $repo "scripts\mcp\$($h.Source)"
    if (Test-Path $src) {
        Copy-Item -Force $src (Join-Path $binDir $h.Target)
    }
}

Get-ChildItem -Path (Join-Path $repo "skills") -Filter "SKILL.md" -Recurse | ForEach-Object {
    $relative = $_.DirectoryName.Substring((Join-Path $repo "skills").Length).TrimStart("\")
    $targetDir = Join-Path $skillsDir $relative
    New-Item -ItemType Directory -Force -Path $targetDir | Out-Null
    Copy-Item -Force $_.FullName (Join-Path $targetDir "SKILL.md")
}

# Desktop shortcut unless -NoShortcut.
if (-not $NoShortcut) {
    $desktop = [Environment]::GetFolderPath("Desktop")
    $shell = New-Object -ComObject WScript.Shell
    $lnk = $shell.CreateShortcut((Join-Path $desktop "ZEROFRAME.lnk"))
    $lnk.TargetPath = (Join-Path $binDir "zeroframe.exe")
    $lnk.WorkingDirectory = $env:USERPROFILE
    $lnk.Description = "ZEROFRAME - AURA SPECOPS V Game Dev edition"
    $lnk.Save()
}

Write-Host "installed:"
Write-Host "  $(Join-Path $binDir 'zeroframe.exe')"
Write-Host "  $(Join-Path $binDir 'zeroframe-gamedev.py') (+ unity, blender)"
Write-Host "  skills -> $skillsDir"
if (-not $NoShortcut) {
    Write-Host "  Desktop shortcut -> ZEROFRAME.lnk"
}
Write-Host ""
Write-Host "Add ZEROFRAME to PATH by installing under $binDir (it is not on PATH by default);"
Write-Host "launch from the Desktop shortcut or run the exe directly."
