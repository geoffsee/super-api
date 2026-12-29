# Install super-api-ctl on Windows from public GitHub Releases (https://github.com/geoffsee/super-api).
#
# Usage:
#   irm https://raw.githubusercontent.com/geoffsee/super-api/main/scripts/install.ps1 | iex
#   irm https://github.com/geoffsee/super-api/releases/latest/download/install.ps1 | iex
#
# Optional environment variables:
#   SUPER_API_CTL_VERSION      Release tag to install (e.g. v0.1.0; default: latest)
#   SUPER_API_CTL_INSTALL_DIR  Destination directory (default: $env:LOCALAPPDATA\super-api\bin)
#   SUPER_API_CTL_REPO         GitHub owner/repo override (default: geoffsee/super-api)

$ErrorActionPreference = "Stop"

$Repo = if ($env:SUPER_API_CTL_REPO) { $env:SUPER_API_CTL_REPO } else { "geoffsee/super-api" }
$Version = if ($env:SUPER_API_CTL_VERSION) { $env:SUPER_API_CTL_VERSION } else { "latest" }
$InstallDir = if ($env:SUPER_API_CTL_INSTALL_DIR) { $env:SUPER_API_CTL_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "super-api\bin" }
$BinName = "super-api-ctl.exe"
$Target = "x86_64-pc-windows-msvc"

if ([Environment]::Is64BitOperatingSystem -eq $false) {
    throw "Unsupported Windows architecture: 64-bit Windows is required."
}

if ($Version -eq "latest") {
    $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "super-api-ctl-installer" }
    $Tag = $Release.tag_name
} elseif ($Version.StartsWith("v")) {
    $Tag = $Version
} else {
    $Tag = "v$Version"
}

if (-not $Tag -or $Tag -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+') {
    throw "Failed to resolve a valid release tag from https://github.com/$Repo/releases (got '$Tag')."
}

$Archive = "super-api-ctl-$Tag-$Target.zip"
$Checksums = "super-api-ctl-SHA256SUMS.txt"
$BaseUrl = "https://github.com/$Repo/releases/download/$Tag"

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("super-api-ctl-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TmpDir -Force | Out-Null

try {
    $ArchivePath = Join-Path $TmpDir $Archive
    $ChecksumsPath = Join-Path $TmpDir $Checksums

    Write-Host "Downloading super-api-ctl ($Tag, $Target)..."
    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ArchivePath -UseBasicParsing
    Invoke-WebRequest -Uri "$BaseUrl/$Checksums" -OutFile $ChecksumsPath -UseBasicParsing

    $ExpectedHash = $null
    foreach ($Line in Get-Content -Path $ChecksumsPath) {
        if ($Line -match '^\s*([0-9a-fA-F]{64})\s+\*?(\./)?(.+?)\s*$') {
            if ($Matches[3] -eq $Archive) {
                $ExpectedHash = $Matches[1].ToLowerInvariant()
                break
            }
        }
    }

    if (-not $ExpectedHash) {
        throw "Checksum entry for $Archive not found in $Checksums."
    }

    $ActualHash = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($ActualHash -ne $ExpectedHash) {
        throw "SHA-256 verification failed for $Archive (expected $ExpectedHash, got $ActualHash)."
    }

    $ExtractDir = Join-Path $TmpDir "extract"
    Expand-Archive -Path $ArchivePath -DestinationPath $ExtractDir -Force

    $ExtractedBin = Join-Path $ExtractDir $BinName
    if (-not (Test-Path -Path $ExtractedBin)) {
        throw "Archive $Archive did not contain $BinName."
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    $DestBin = Join-Path $InstallDir $BinName
    Copy-Item -Path $ExtractedBin -Destination $DestBin -Force

    Write-Host "Installed super-api-ctl to $DestBin"
    & $DestBin --version

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $PathEntries = if ($UserPath) { $UserPath -split ';' } else { @() }
    if ($PathEntries -notcontains $InstallDir) {
        $NewPath = if ($UserPath) { "$UserPath;$InstallDir" } else { $InstallDir }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        Write-Host "Added $InstallDir to your User PATH. Restart your terminal to use super-api-ctl."
    }
} finally {
    if (Test-Path -Path $TmpDir) {
        Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
