param([string]$Version = $env:WHAZZAP_VERSION)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location $PSScriptRoot
if (!$Version) {
    $metadata = cargo metadata --format-version 1 --locked --no-deps | ConvertFrom-Json
    $Version = ($metadata.packages | Where-Object name -eq whazzap).version
}
if ($Version -cnotmatch '\A(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\z') {
    throw "Versi harus berupa MAJOR.MINOR.PATCH"
}
$env:WHAZZAP_VERSION = $Version
cargo build --release --locked
New-Item -ItemType Directory -Force dist | Out-Null
$base = "Whazzap-$Version-x64"
$exe = "dist/$base.exe"
$installer = "dist/$base-Setup.exe"
$zip = "dist/$base.zip"
Copy-Item target/release/whazzap.exe $exe
rustc -C debuginfo=0 -C strip=symbols --edition 2024 setup.rs -o $installer
$symbols = [IO.Path]::ChangeExtension($installer,'pdb')
if (Test-Path -LiteralPath $symbols) {
    Move-Item -LiteralPath $symbols -Destination target/setup-release.pdb -Force
}
Copy-Item README.md,CHANGELOG.md,AUDIT.md,VERIFICATION.md dist
& "$PSScriptRoot/notices.ps1"
$files = @($exe,$installer)
$sums = foreach ($file in $files) {
    "$((Get-FileHash $file).Hash)  $(Split-Path $file -Leaf)"
}
$checksumPath = Join-Path $PSScriptRoot 'dist/SHA256SUMS.txt'
[IO.File]::WriteAllText($checksumPath, ($sums -join "`n") + "`n")
$files += 'dist/README.md','dist/THIRD-PARTY-NOTICES.txt','dist/VERIFICATION.md','dist/AUDIT.md','dist/CHANGELOG.md','dist/SHA256SUMS.txt'
Compress-Archive -Path $files -DestinationPath $zip -Force
[IO.File]::AppendAllText($checksumPath, "$((Get-FileHash $zip).Hash)  $(Split-Path $zip -Leaf)`n")
