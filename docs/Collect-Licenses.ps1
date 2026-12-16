param(
    [Parameter(Mandatory=$true)][string]$Destination,
    [Parameter(Mandatory=$true)][string]$MetadataJson,
    [string]$TreeFile,
    [string]$EmbeddedJson
)
$ErrorActionPreference='Stop'
$metadata=Get-Content -LiteralPath $MetadataJson -Raw | ConvertFrom-Json
$resolved=@($metadata.resolve.nodes | ForEach-Object { $_.id })
$packages=@($metadata.packages | Where-Object { $_.id -in $resolved } | Sort-Object name,version)
if ($TreeFile) {
    $used=@{}
    foreach ($line in (Get-Content -LiteralPath $TreeFile)) {
        if ($line -match '^([^ ]+) v([^ ]+)') { $used["$($Matches[1])@$($Matches[2])"]=$true }
    }
    $packages=@($packages | Where-Object { $used.ContainsKey("$($_.name)@$($_.version)") })
    if ($packages.Count -lt 2) { throw 'Dependency tree did not match resolved packages' }
}
New-Item -ItemType Directory -Force -Path $Destination | Out-Null
$dest=(Resolve-Path -LiteralPath $Destination).Path
$inventory=@()
$embedded=@()
$eguiNames=@('ecolor','eframe','egui','egui_glow','egui-wgpu','egui-winit','emath','epaint','epaint_default_fonts')
foreach ($pkg in $packages) {
    # The application itself is not a third-party dependency.
    if (-not $pkg.source) { continue }
    $root=Split-Path -Parent $pkg.manifest_path
    $packageDir=Join-Path $dest ("{0}-{1}" -f $pkg.name,$pkg.version)
    $found=@()
    $files=@(Get-ChildItem -LiteralPath $root -File -Recurse -Force | Where-Object {
        $_.Name -match '^(LICENSE|LICENCE|COPYING|COPYRIGHT|NOTICE|OFL|UFL|UNLICENSE|AUTHORS)([._-].*)?$' -or
        $_.Name -match '^(Ubuntu|SIL|Open.Font).*(license|licence|OFL|UFL)' -or
        $_.Name -match '[-_. ](license|licence|copyright|notice)([._-].*)?$'
    })
    if ($pkg.license_file) {
        $explicit=Join-Path $root $pkg.license_file
        if (Test-Path -LiteralPath $explicit -PathType Leaf) { $files+=Get-Item -LiteralPath $explicit }
    }
    foreach ($file in ($files | Sort-Object FullName -Unique)) {
        $prefix=$root.TrimEnd([char[]]@('\','/'))+[System.IO.Path]::DirectorySeparatorChar
        if (-not $file.FullName.StartsWith($prefix,[System.StringComparison]::OrdinalIgnoreCase)) { throw "License path outside package: $($pkg.name)" }
        $relative=$file.FullName.Substring($prefix.Length)
        if ($relative -eq '..' -or $relative.StartsWith('..\') -or [System.IO.Path]::IsPathRooted($relative)) {
            throw "License path outside package: $($pkg.name)"
        }
        $target=Join-Path $packageDir $relative
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
        Copy-Item -LiteralPath $file.FullName -Destination $target -Force
        $found+=$relative
    }
    if ($pkg.version -eq '0.31.1' -and $pkg.name -in $eguiNames) {
        $supplement=Join-Path $PSScriptRoot 'licenses/egui-0.31.1'
        $names=@('LICENSE-MIT','LICENSE-APACHE','SOURCE.md')
        if ($pkg.name -eq 'epaint_default_fonts') { $names+='emoji-icon-font-mit-license.txt' }
        foreach ($name in $names) {
            $relative=Join-Path 'upstream' $name
            $target=Join-Path $packageDir $relative
            New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
            Copy-Item -LiteralPath (Join-Path $supplement $name) -Destination $target -Force
            $found+=$relative
        }
    }
    # Four crates in the reviewed Windows graph omit license texts.
    # Recover only known text files, at the exact VCS revision recorded by
    # Cargo in the downloaded package. Never execute upstream files.
    $knownUpstream=@{
        'clipboard-win@5.5.0'=@{repo='DoumanAsh/clipboard-win';files=@('LICENSE')}
        'gl_generator@0.14.0'=@{repo='rust-windowing/gl-rs';files=@('LICENSE')}
        'khronos_api@3.1.0'=@{repo='rust-windowing/gl-rs';files=@('LICENSE')}
        'profiling@1.0.18'=@{repo='aclysma/profiling';files=@('LICENSE-APACHE','LICENSE-MIT')}
    }
    $key="$($pkg.name)@$($pkg.version)"
    $upstreamIncomplete=$false
    if ($knownUpstream.ContainsKey($key) -and $found.Count -eq 0) {
        $info=$knownUpstream[$key]
        $vcsPath=Join-Path $root '.cargo_vcs_info.json'
        $sha=$null
        if (Test-Path -LiteralPath $vcsPath -PathType Leaf) {
            $vcs=Get-Content -LiteralPath $vcsPath -Raw | ConvertFrom-Json
            $sha=$vcs.git.sha1
            if ($vcs.git.dirty) { $sha=$null }
        }
        if ($sha -match '^[a-fA-F0-9]{40}$') {
            $sources=@()
            foreach ($name in $info.files) {
                try {
                    $url="https://raw.githubusercontent.com/$($info.repo)/$sha/$name"
                    $relative=Join-Path 'upstream' $name
                    $target=Join-Path $packageDir $relative
                    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
                    Invoke-WebRequest -UseBasicParsing -Uri $url -TimeoutSec 20 -OutFile $target
                    $text=Get-Content -LiteralPath $target -Raw -Encoding utf8
                    if ($text.Length -lt 200 -or $text.Length -gt 100000 -or $text -notmatch '(?i)(license|licence|permission)') {
                        throw 'Unexpected license file contents'
                    }
                    $found+=$relative
                    $sources+=("$url SHA256="+(Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash)
                } catch {
                    $upstreamIncomplete=$true
                    Write-Warning "Unable to verify upstream license for ${key}: $($_.Exception.Message)"
                }
            }
            if ($sources.Count -gt 0) {
                $relative=Join-Path 'upstream' 'SOURCE.txt'
                $sources | Set-Content -LiteralPath (Join-Path $packageDir $relative) -Encoding utf8
                $found+=$relative
            }
        } else {
            $upstreamIncomplete=$true
            Write-Warning "No clean Cargo VCS revision for $key; manual license review required."
        }
    }
    # The Khronos registry can include its own copyright/license statements
    # inside the XML used by the build-time binding generator.
    if ($pkg.name -eq 'khronos_api') {
        $registryNotices=@()
        foreach ($xml in (Get-ChildItem -LiteralPath $root -File -Recurse -Filter '*.xml')) {
            $xmlText=Get-Content -LiteralPath $xml.FullName -Raw -Encoding utf8
            foreach ($match in [regex]::Matches($xmlText,'(?is)(<comment>.*?</comment>|<!--.*?-->)')) {
                if ($match.Value -match '(?i)copyright|SPDX-License-Identifier|permission is hereby granted|licensed under') {
                    $registryNotices+=("$($xml.Name): "+$match.Value)
                }
            }
        }
        if ($registryNotices.Count -gt 0) {
            $relative='KHRONOS-REGISTRY-NOTICES.txt'
            New-Item -ItemType Directory -Force -Path $packageDir | Out-Null
            $registryNotices | Sort-Object -Unique | Set-Content -LiteralPath (Join-Path $packageDir $relative) -Encoding utf8
            $found+=$relative
        }
    }
    $needsReview=($found.Count -eq 0 -or -not $pkg.license -or $upstreamIncomplete)
    $textParts=@("Package: $($pkg.name) $($pkg.version)","License: $($pkg.license)","Source: $($pkg.repository)")
    foreach ($file in $found) {
        $textParts+=("---- "+$file+" ----")
        $textParts+=(Get-Content -LiteralPath (Join-Path $packageDir $file) -Raw -Encoding utf8)
    }
    if ($needsReview) { $textParts+='Full source notices require manual verification; this entry is not a complete license text.' }
    $embedded+=[pscustomobject]@{
        name=$pkg.name;version=$pkg.version;license=[string]$pkg.license;repository=$pkg.repository
        text=($textParts -join "`n`n");needs_review=$needsReview
    }
    $inventory+=[pscustomobject]@{
        name=$pkg.name;version=$pkg.version;license=$pkg.license;repository=$pkg.repository
        notice_files=@($found);needs_review=$needsReview
    }
}
ConvertTo-Json -InputObject @($inventory) -Depth 5 | Set-Content -LiteralPath (Join-Path $dest 'inventory.json') -Encoding utf8
if ($EmbeddedJson) {
    if ($embedded.Count -eq 0) { throw 'No notices collected' }
    $json=ConvertTo-Json -InputObject @($embedded) -Depth 5 -Compress
    [System.IO.File]::WriteAllText($EmbeddedJson,$json,(New-Object System.Text.UTF8Encoding($false)))
}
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
