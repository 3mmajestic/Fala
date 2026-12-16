param(
    [Parameter(Mandatory=$true)][string]$Destination,
    [Parameter(Mandatory=$true)][string]$MetadataJson
)
$ErrorActionPreference='Stop'
$metadata=Get-Content -LiteralPath $MetadataJson -Raw | ConvertFrom-Json
$resolved=@($metadata.resolve.nodes | ForEach-Object { $_.id })
$packages=@($metadata.packages | Where-Object { $_.id -in $resolved } | Sort-Object name,version)
New-Item -ItemType Directory -Force -Path $Destination | Out-Null
$dest=(Resolve-Path -LiteralPath $Destination).Path
$inventory=@()
foreach ($pkg in $packages) {
    # The application itself is not a third-party dependency.
    if (-not $pkg.source) { continue }
    $root=Split-Path -Parent $pkg.manifest_path
    $packageDir=Join-Path $dest ("{0}-{1}" -f $pkg.name,$pkg.version)
    $found=@()
    $files=@(Get-ChildItem -LiteralPath $root -File -Recurse -Force | Where-Object {
        $_.Name -match '^(LICENSE|LICENCE|COPYING|COPYRIGHT|NOTICE|OFL|UFL|UNLICENSE|AUTHORS)([._-].*)?$' -or
        $_.Name -match '^(Ubuntu|SIL|Open.Font).*(license|licence|OFL|UFL)'
    })
    if ($pkg.license_file) {
        $explicit=Join-Path $root $pkg.license_file
        if (Test-Path -LiteralPath $explicit -PathType Leaf) { $files+=Get-Item -LiteralPath $explicit }
    }
    foreach ($file in ($files | Sort-Object FullName -Unique)) {
        $relative=[System.IO.Path]::GetRelativePath($root,$file.FullName)
        if ($relative -eq '..' -or $relative.StartsWith('..\') -or [System.IO.Path]::IsPathRooted($relative)) {
            throw "License path outside package: $($pkg.name)"
        }
        $target=Join-Path $packageDir $relative
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
        Copy-Item -LiteralPath $file.FullName -Destination $target -Force
        $found+=$relative
    }
    $inventory+=[pscustomobject]@{
        name=$pkg.name;version=$pkg.version;license=$pkg.license;repository=$pkg.repository
        notice_files=@($found);needs_review=($found.Count -eq 0 -or -not $pkg.license)
    }
}
ConvertTo-Json -InputObject @($inventory) -Depth 5 | Set-Content -LiteralPath (Join-Path $dest 'inventory.json') -Encoding utf8
$missing=@($inventory | Where-Object needs_review)
if ($missing.Count -gt 0) {
    Write-Warning ("Packages requiring manual license review: "+(($missing | ForEach-Object {"$($_.name) $($_.version)"}) -join ', '))
}
@'
Third-party notices collected from the exact Cargo dependency sources used by this build.
See inventory.json for package versions, license expressions and copied files.
This is a candidate notice bundle, not a legal opinion or a complete license-compliance certification.
Review packages marked needs_review, font notices and any additional obligations before distribution.
External tools (yt-dlp, FFmpeg, FFprobe, optional Deno) are not included.
'@ | Set-Content -LiteralPath (Join-Path $dest 'README.txt') -Encoding utf8
