# Cyore installer for Windows (add-easy-install).
#
#   irm https://github.com/anonto42/cyore_ai/releases/latest/download/install.ps1 | iex
#
# The same steps as install.sh: pick the version (the release this script came from, or
# -Version / $env:CYORE_VERSION), stop if it is already installed, download the release zip and
# SHA256SUMS.txt from GitHub Releases, refuse to install on a checksum mismatch, put cyore.exe in
# %USERPROFILE%\.cyore\bin (no admin), and add that folder to your user PATH once.
# Then it downloads Cyore's language model (about 560 MB, once, checksum checked) into
# %LOCALAPPDATA%\cyore; -NoModel or $env:CYORE_NO_MODEL leaves it out. Cyore works without it.
# Your shortcuts and learned tools are never touched. Run it again (or `cyore upgrade`) to update.
#
# With options, download it first:  .\install.ps1 -Version 0.9.0   .\install.ps1 -Uninstall

param(
    [string]$Version = $env:CYORE_VERSION,
    [string]$Dir = $env:CYORE_INSTALL_DIR,
    [string]$Binary = "",
    [switch]$Force,
    [switch]$NoModifyPath,
    [switch]$NoModel,
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"   # Invoke-WebRequest is much faster without the bar
# Windows PowerShell 5.1 may default to old TLS versions that GitHub refuses.
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = "anonto42/cyore_ai"
# The release this copy belongs to; the release workflow writes it in.
$StampedVersion = ""
$ReleaseUrl = if ($env:CYORE_RELEASE_URL) { $env:CYORE_RELEASE_URL } else { "https://github.com/$Repo/releases" }
if (-not $Dir) { $Dir = Join-Path $HOME ".cyore\bin" }
$Exe = Join-Path $Dir "cyore.exe"

# Stops with an error. Never `exit`: run through `irm | iex`, exit would close the user's window.
function Fail([string]$Message) {
    throw "cyore install: $Message"
}

function Get-InstalledVersion {
    if (-not (Test-Path $Exe)) { return "" }
    try {
        $line = (& $Exe --version 2>$null | Select-Object -First 1)
        if ($line -match '^cyore (\S+)') { return $Matches[1] }
    } catch { }
    return ""
}

function Remove-FromUserPath {
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if (-not $userPath) { return }
    $parts = $userPath.Split(";") | Where-Object { $_ -and ($_.TrimEnd("\") -ne $Dir.TrimEnd("\")) }
    [Environment]::SetEnvironmentVariable("Path", ($parts -join ";"), "User")
}

function Add-ToUserPath {
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $parts = if ($userPath) { $userPath.Split(";") } else { @() }
    if ($parts | Where-Object { $_.TrimEnd("\") -eq $Dir.TrimEnd("\") }) { return }
    if ($NoModifyPath) {
        Write-Host "Add $Dir to your PATH to run cyore from anywhere."
        return
    }
    [Environment]::SetEnvironmentVariable("Path", (($parts + $Dir) -join ";"), "User")
    $env:Path = "$env:Path;$Dir"
    Write-Host "Added $Dir to your user PATH. Open a new terminal to use cyore everywhere."
}

# Versions before 0.21 would read `model install --yes` as a request.
function Test-KnowsModel {
    try { return [bool]((& $Exe --help 2>$null) -match 'model install --yes') } catch { return $false }
}

# The language model, once Cyore itself is in place; cyore pins and checks it. A failure leaves a
# working Cyore, and the next run continues it.
function Add-Model {
    if ($NoModel -or $env:CYORE_NO_MODEL -or -not (Test-KnowsModel)) { return }
    & $Exe model install --yes
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Cyore works without its language model. To try again: cyore model install"
    }
}

# Everything below is one function, so finishing early is a `return`, not an `exit`.
function Invoke-CyoreInstall {
# ---- uninstall -------------------------------------------------------------------------------

if ($Uninstall) {
    if ((Test-Path $Exe) -and (Test-KnowsModel)) { & $Exe model remove --yes }
    foreach ($file in @($Exe, (Join-Path $Dir "cyore.old.exe"))) {
        if (Test-Path $file) { Remove-Item -Force $file }
    }
    Remove-FromUserPath
    if ((Test-Path $Dir) -and -not (Get-ChildItem $Dir)) { Remove-Item $Dir }
    Write-Host "Removed Cyore from $Dir and from your PATH. Your shortcuts and learned tools were kept."
    return
}

# ---- install ---------------------------------------------------------------------------------

$tmp = Join-Path ([IO.Path]::GetTempPath()) ("cyore-install-" + [Guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    if ($Binary) {
        if (-not (Test-Path $Binary)) { Fail "no such file: $Binary" }
        $source = $Binary
        $Version = "(local build)"
    } else {
        $Version = "$Version".TrimStart("v")
        if (-not $Version) { $Version = $StampedVersion }
        if (-not $Version) {
            # A copy straight from the repository: ask GitHub which release is the latest.
            $latest = Invoke-RestMethod "https://api.github.com/repos/$Repo/releases/latest"
            $Version = "$($latest.tag_name)".TrimStart("v")
        }
        if (-not $Version) { Fail "could not find the latest release (pass -Version X.Y.Z)" }
        if (-not $Force -and (Get-InstalledVersion) -eq $Version) {
            Write-Host "Cyore $Version is already installed in ${Dir}: up to date."
            Add-ToUserPath
            Add-Model
            return
        }
        if ($env:PROCESSOR_ARCHITECTURE -notin @("AMD64", "ARM64")) {
            Fail "there is no Cyore release for $env:PROCESSOR_ARCHITECTURE"
        }
        # One x86_64 build; Windows on ARM runs it through its built-in emulation.
        $target = "x86_64-pc-windows-msvc"
        $tag = "v$Version"
        $archive = "cyore-$tag-$target.zip"
        Write-Host "Downloading Cyore $Version for $target..."
        Invoke-WebRequest -UseBasicParsing "$ReleaseUrl/download/$tag/$archive" -OutFile (Join-Path $tmp $archive)
        Invoke-WebRequest -UseBasicParsing "$ReleaseUrl/download/$tag/SHA256SUMS.txt" -OutFile (Join-Path $tmp "SHA256SUMS.txt")
        # Check the zip against the release's list before unpacking anything.
        $expected = ""
        foreach ($line in Get-Content (Join-Path $tmp "SHA256SUMS.txt")) {
            $fields = $line -split '\s+'
            if ($fields.Count -ge 2 -and $fields[1].TrimStart("*") -eq $archive) { $expected = $fields[0]; break }
        }
        if (-not $expected) { Fail "SHA256SUMS.txt has no line for $archive" }
        $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $archive)).Hash
        if ($actual -ne $expected) {
            Fail "checksum mismatch for $archive (expected $expected, got $actual): nothing was installed"
        }
        Write-Host "Checksum OK."
        Expand-Archive -Path (Join-Path $tmp $archive) -DestinationPath $tmp -Force
        $source = Join-Path $tmp "cyore-$tag-$target\cyore.exe"
        if (-not (Test-Path $source)) { Fail "the archive has no cyore.exe" }
    }

    New-Item -ItemType Directory -Force -Path $Dir | Out-Null
    # A running cyore.exe cannot be overwritten, but it can be renamed out of the way.
    $old = Join-Path $Dir "cyore.old.exe"
    if (Test-Path $old) { Remove-Item -Force $old -ErrorAction SilentlyContinue }
    if (Test-Path $Exe) { Move-Item -Force $Exe $old }
    Copy-Item $source $Exe
    if (Test-Path $old) { Remove-Item -Force $old -ErrorAction SilentlyContinue }

    Write-Host "Installed Cyore $Version to $Exe."
    Add-ToUserPath
    Add-Model
    Write-Host "Run: cyore    (update later with: cyore upgrade)"
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
}

Invoke-CyoreInstall
