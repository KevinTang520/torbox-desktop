param([string]$Tag)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$version = (Get-Content (Join-Path $root 'package.json') -Raw | ConvertFrom-Json).version
if (!$Tag) { $Tag = "v$version-beta" }
if ($Tag -notin @("v$version", "v$version-beta")) { throw 'Tag does not match the package version.' }
$release = Join-Path $root 'src-tauri/target/release'
$portable = Join-Path $release 'torbox-desktop.exe'
$setup = Join-Path $release "bundle/nsis/TorBox Desktop_${version}_x64-setup.exe"
if ((Get-Item $portable).VersionInfo.ProductVersion -ne $version) { throw 'Build the new version first.' }

function Get-ArtifactDigest([string]$FilePath) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        $bytes = $sha.ComputeHash([IO.File]::ReadAllBytes($FilePath))
        return [BitConverter]::ToString($bytes).Replace('-', '').ToLowerInvariant()
    } finally { $sha.Dispose() }
}

$key = [Security.Cryptography.CngKey]::Open('TorBoxDesktop.Release.P256.v1')
$signer = [Security.Cryptography.ECDsaCng]::new($key)
try {
    $publicBlob = $key.Export([Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob)
    [byte[]]$point = @(4) + $publicBlob[8..71]
    if ([Convert]::ToBase64String($point) -cne (Get-Content (Join-Path $root 'src-tauri/update.pub') -Raw).Trim()) {
        throw 'Signing key differs from the pinned update key.'
    }
    $payload = [ordered]@{
        tag = $Tag
        portable = (Get-ArtifactDigest $portable)
        setup = (Get-ArtifactDigest $setup)
    } | ConvertTo-Json -Compress
    $signature = $signer.SignData([Text.Encoding]::UTF8.GetBytes($payload),[Security.Cryptography.HashAlgorithmName]::SHA256)
    $manifest = [ordered]@{payload=$payload; signature=[Convert]::ToBase64String($signature)} | ConvertTo-Json
    [IO.File]::WriteAllText((Join-Path $release 'update.json'),$manifest)
} finally {
    $signer.Dispose()
    $key.Dispose()
}
