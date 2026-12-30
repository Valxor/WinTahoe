# Prepares a release of WinTahoe: the three files to put on GitHub.
#   powershell -ExecutionPolicy Bypass -File scripts\make-release.ps1            builds everything first
#   powershell -ExecutionPolicy Bypass -File scripts\make-release.ps1 -NoBuild   uses target\release as it is
# Before: write the new version at the top of releases\changelog.json and in PRODUCT_VERSION (common\src\install\mod.rs).
# It needs the private key %USERPROFILE%\.wintahoe\update-signing.key (winrust-sign keygen wintahoe-key.pub makes the pair, once).
# Nothing is sent anywhere: the last line says how to publish it.
param([switch]$NoBuild)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Set-Location $root
if (-not $NoBuild) {
    # the programs go public: without this they hold the paths of this PC, and the name of its user in them. The variable takes the
    # place of the flags in .cargo\config.toml, so those are repeated here
    $flags = '-Ctarget-feature=+crt-static', "--remap-path-prefix=$env:USERPROFILE=~", "--remap-path-prefix=$root=WinTahoe"
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
    try { & "$PSScriptRoot\build-all.ps1" } finally { Remove-Item Env:CARGO_ENCODED_RUSTFLAGS }
    foreach ($f in @(Get-Item "$root\payload\*.exe") + (Get-Item "$root\target\release\plugin-launcher.exe")) {
        $text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($f.FullName))
        if ($text.IndexOf($env:USERPROFILE, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$($f.Name) holds a path of this PC" }
    }
}
cargo build --release --offline -q -p winrust-sign; if ($LASTEXITCODE) { throw 'winrust-sign build failed' }
$tmp = Join-Path $root 'target\publication\new'
if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force }
$version = & "$root\target\release\winrust-sign.exe" publish "$root\target\release\plugin-launcher.exe" "$root\releases\changelog.json" "$root\payload" $tmp
if ($LASTEXITCODE) { throw 'the release was not made' }
$out = Join-Path $root "target\publication\v$version"
if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force }
Move-Item -LiteralPath $tmp -Destination $out
Get-ChildItem -LiteralPath $out | ForEach-Object { '{0,-18} {1,8:n1} MB' -f $_.Name, ($_.Length / 1MB) }
"Version $version is ready: $out"
"To publish: bash scripts/publish-release.sh $version target/publication/v$version"
