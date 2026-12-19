param(
    [Parameter(Mandatory = $true)][string] $Binary,
    [Parameter(Mandatory = $true)][string] $Version,
    [Parameter(Mandatory = $true)][ValidateSet('x64', 'arm64')][string] $Architecture
)

$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/../.."
$Binary = (Resolve-Path $Binary).Path
$Output = New-Item -ItemType Directory -Path dist -Force
$Work = New-Item -ItemType Directory -Path (Join-Path ([System.IO.Path]::GetTempPath()) ([guid]::NewGuid()))
try {
    Copy-Item $Binary "$Work/droidxis.exe"
    Copy-Item LICENSE, README.md $Work
    Compress-Archive -Path "$Work/*" -DestinationPath "$Output/DroidXis-$Version-windows-$Architecture.zip" -Force

    if ($Architecture -eq 'x64') {
        $WixTools = Join-Path $Work 'wix'
        $env:DOTNET_ROLL_FORWARD = 'Major'
        dotnet tool install --tool-path $WixTools wix --version 4.0.6
        if ($LASTEXITCODE -ne 0) { throw 'WiX installation failed' }
        & "$WixTools/wix.exe" build -arch x64 -b (Get-Location).Path -d "Version=$Version" -d "Binary=$Binary" `
            -o "$Output/DroidXis-$Version-windows-x64.msi" packaging/windows/DroidXis.wxs
        if ($LASTEXITCODE -ne 0) { throw 'MSI generation failed' }
    }
} finally {
    Remove-Item $Work -Recurse -Force
}
