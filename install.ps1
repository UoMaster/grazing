[CmdletBinding()]
param(
    [string]$Version = $env:GRAZING_VERSION,
    [string]$InstallDir = $env:GRAZING_INSTALL_DIR,
    [string]$BaseUrl = $env:GRAZING_BASE_URL
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

if ($env:OS -ne "Windows_NT") {
    Write-Error "install.ps1 supports Windows only. Use install.sh on Linux or macOS."
    exit 1
}

if (-not [Environment]::Is64BitOperatingSystem) {
    Write-Error "grazing requires 64-bit Windows."
    exit 1
}

if ($PSVersionTable.PSVersion.Major -lt 5) {
    Write-Error "PowerShell 5 or newer is required."
    exit 1
}

[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = "UoMaster/grazing"
$Target = "x86_64-pc-windows-msvc"
$Archive = "grazing-$Target.zip"

if ([string]::IsNullOrWhiteSpace($Version)) {
    $Version = "latest"
}
if ([string]::IsNullOrWhiteSpace($BaseUrl)) {
    if ($Version -eq "latest") {
        $BaseUrl = "https://github.com/$Repo/releases/latest/download"
    } else {
        $BaseUrl = "https://github.com/$Repo/releases/download/$Version"
    }
}
$BaseUrl = $BaseUrl.TrimEnd("/")

if ([string]::IsNullOrWhiteSpace($InstallDir)) {
    $InstallDir = Join-Path $env:LOCALAPPDATA "Programs\grazing\bin"
}
$InstallDir = [System.IO.Path]::GetFullPath($InstallDir)

$TempDir = Join-Path $env:TEMP ("grazing-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir | Out-Null

try {
    $ArchiveUrl = "$BaseUrl/$Archive"
    $ChecksumsUrl = "$BaseUrl/SHA256SUMS"
    $ArchivePath = Join-Path $TempDir $Archive
    $ChecksumsPath = Join-Path $TempDir "SHA256SUMS"

    Write-Host "downloading $ArchiveUrl"
    Invoke-WebRequest -UseBasicParsing -Uri $ArchiveUrl -OutFile $ArchivePath
    try {
        Invoke-WebRequest -UseBasicParsing -Uri $ChecksumsUrl -OutFile $ChecksumsPath
    } catch {
        throw "cannot download SHA256SUMS from $ChecksumsUrl"
    }

    $Expected = $null
    foreach ($line in Get-Content -LiteralPath $ChecksumsPath) {
        if ($line -match '^([0-9a-fA-F]{64})\s+\*?(.+)$' -and $Matches[2].Trim() -eq $Archive) {
            $Expected = $Matches[1].ToLowerInvariant()
            break
        }
    }
    if ([string]::IsNullOrWhiteSpace($Expected)) {
        throw "SHA256SUMS does not list $Archive"
    }
    $Actual = (Get-FileHash -LiteralPath $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Actual -ne $Expected) {
        throw "checksum mismatch for $Archive"
    }

    $ExtractDir = Join-Path $TempDir "package"
    Expand-Archive -LiteralPath $ArchivePath -DestinationPath $ExtractDir -Force
    $Binary = Join-Path $ExtractDir "grazing.exe"
    if (-not (Test-Path -LiteralPath $Binary -PathType Leaf)) {
        throw "archive does not contain grazing.exe"
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    $Destination = Join-Path $InstallDir "grazing.exe"
    if (Test-Path -LiteralPath $Destination -PathType Leaf) {
        $registrationPath = Join-Path $env:USERPROFILE ".grazing\service.json"
        if (Test-Path -LiteralPath $registrationPath -PathType Leaf) {
            try {
                $registration = Get-Content -LiteralPath $registrationPath -Raw | ConvertFrom-Json
                $jobs = Invoke-RestMethod -Uri "$($registration.url)/api/jobs" `
                    -Headers @{ Authorization = "Bearer $($registration.token)" } `
                    -TimeoutSec 3
                $active = @($jobs.jobs | Where-Object { $_.status -in @("queued", "running") })
                if ($active.Count -gt 0) {
                    throw "grazing has $($active.Count) active job(s); finish or cancel them before upgrading."
                }
            } catch {
                if ($_.Exception.Message -like "grazing has * active job(s)*") {
                    throw
                }
            }
        }
        try {
            & $Destination service stop *> $null
        } catch {
        }
    }
    $copied = $false
    for ($attempt = 0; $attempt -lt 10; $attempt++) {
        try {
            Copy-Item -LiteralPath $Binary -Destination $Destination -Force
            $copied = $true
            break
        } catch {
            Start-Sleep -Milliseconds 200
        }
    }
    if (-not $copied) {
        throw "cannot replace $Destination; stop grazing and run the installer again."
    }

    $EnvironmentKey = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
    if ($null -eq $EnvironmentKey) {
        throw "cannot open the user environment registry key"
    }
    try {
        $Options = [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames
        $CurrentPath = $EnvironmentKey.GetValue("Path", "", $Options)
        try {
            $PathKind = if ($EnvironmentKey.GetValueKind("Path") -eq [Microsoft.Win32.RegistryValueKind]::ExpandString) {
                [Microsoft.Win32.RegistryValueKind]::ExpandString
            } else {
                [Microsoft.Win32.RegistryValueKind]::String
            }
        } catch {
            $PathKind = [Microsoft.Win32.RegistryValueKind]::ExpandString
        }
        $Segments = @()
        if (-not [string]::IsNullOrWhiteSpace($CurrentPath)) {
            $Segments = $CurrentPath.Split(";", [System.StringSplitOptions]::RemoveEmptyEntries)
        }
        $Exists = $false
        $NormalizedInstall = [System.IO.Path]::GetFullPath($InstallDir).TrimEnd("\")
        foreach ($segment in $Segments) {
            $candidate = [Environment]::ExpandEnvironmentVariables($segment.Trim().Trim('"'))
            try {
                $candidate = [System.IO.Path]::GetFullPath($candidate).TrimEnd("\")
            } catch {
                $candidate = $candidate.TrimEnd("\")
            }
            if ($candidate -ieq $NormalizedInstall) {
                $Exists = $true
                break
            }
        }
        if (-not $Exists) {
            $NewPath = (($InstallDir) + ";" + ($Segments -join ";")).TrimEnd(";")
            $EnvironmentKey.SetValue("Path", $NewPath, $PathKind)
        }
    } finally {
        $EnvironmentKey.Close()
    }

    try {
        if (-not ("GrazingInstaller.NativeMethods" -as [type])) {
            Add-Type -Namespace GrazingInstaller -Name NativeMethods -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("user32.dll", SetLastError = true, CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
public static extern System.IntPtr SendMessageTimeout(
    System.IntPtr hWnd,
    uint message,
    System.UIntPtr wParam,
    string lParam,
    uint flags,
    uint timeout,
    out System.UIntPtr result);
'@
        }
        $Result = [UIntPtr]::Zero
        [GrazingInstaller.NativeMethods]::SendMessageTimeout(
            [IntPtr]0xffff,
            0x1a,
            [UIntPtr]::Zero,
            "Environment",
            0x0002,
            1000,
            [ref]$Result
        ) | Out-Null
    } catch {
    }

    Write-Host ""
    Write-Host "installed grazing to $Destination"
    if (-not $Exists) {
        Write-Host "added $InstallDir to the user PATH; open a new terminal to use it"
    }
    & $Destination --version
    if ($LASTEXITCODE -ne 0) {
        throw "installed grazing failed to run."
    }
} finally {
    Remove-Item -LiteralPath $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}
