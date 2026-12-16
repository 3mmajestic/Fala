$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$manifest=Join-Path $root 'rust/Cargo.toml'
$target=Join-Path $root 'rust/target'
New-Item -ItemType Directory -Force $target | Out-Null
$meta=Join-Path $target 'fala-cargo-metadata.json'
$tree=Join-Path $target 'fala-cargo-tree.txt'
$bundle=Join-Path $target 'fala-notices.json'
cargo metadata --locked --format-version 1 --manifest-path $manifest --features gui --filter-platform x86_64-pc-windows-msvc | Set-Content -LiteralPath $meta -Encoding utf8
if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed' }
cargo tree --locked --manifest-path $manifest --features gui --target x86_64-pc-windows-msvc --edges normal,build --prefix none --format '{p}' | Set-Content -LiteralPath $tree -Encoding utf8
if ($LASTEXITCODE -ne 0) { throw 'Cargo tree failed' }
& (Join-Path $PSScriptRoot 'Collect-Licenses.ps1') -Destination (Join-Path $target 'fala-license-audit') -MetadataJson $meta -TreeFile $tree -EmbeddedJson $bundle
if (-not (Test-Path -LiteralPath $bundle -PathType Leaf)) { throw 'Embedded license bundle missing' }
