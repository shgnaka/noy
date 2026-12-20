& {
    # Windows PowerShell 5.1 / PowerShell 7, x64
    $ErrorActionPreference = 'Stop'
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'Requires 64-bit Windows.' }
    $repo = 'shgnaka/noy'
    $asset = 'noy-Windows-X64.exe'
    $dir = Join-Path $env:LOCALAPPDATA 'Programs\noy'
    $tmp = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
    New-Item -ItemType Directory -Path $tmp | Out-Null
    try {
        $ProgressPreference = 'SilentlyContinue'
        $base = "https://github.com/$repo/releases/latest/download"
        foreach ($name in @('SHA256SUMS', $asset)) {
            Invoke-WebRequest -UseBasicParsing -Uri "$base/$name" -OutFile (Join-Path $tmp $name)
        }
        $exe = Join-Path $tmp $asset
        $hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
        if ((Get-Content -LiteralPath (Join-Path $tmp 'SHA256SUMS')) -notcontains "$hash  $asset") {
            throw 'SHA256 verification failed.'
        }
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
        $dest = Join-Path $dir 'noy.exe'
        Copy-Item -LiteralPath $exe -Destination $dest -Force
        $userPath = [Environment]::GetEnvironmentVariable('Path','User')
        if (($userPath -split ';') -notcontains $dir) {
            $updated = if ($userPath) { $userPath.TrimEnd(';') + ';' + $dir } else { $dir }
            [Environment]::SetEnvironmentVariable('Path',$updated,'User')
        }
        if (($env:Path -split ';') -notcontains $dir) { $env:Path += ";$dir" }
        & $dest --version
        if ($LASTEXITCODE -ne 0) { throw 'noy failed to start.' }
    } finally {
        Remove-Item -LiteralPath $tmp -Recurse -Force
    }
}
