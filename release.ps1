$ErrorActionPreference="Stop"
cargo build --release --locked
if ($LASTEXITCODE) {throw "Build gagal"}
New-Item -ItemType Directory -Force dist|Out-Null
$file="dist/Whazzap-0.1.0-x64-Setup.exe"
rustc -C debuginfo=0 -C strip=symbols --edition 2024 setup.rs -o $file
if ($LASTEXITCODE) {throw "Installer gagal"}
$symbols=[IO.Path]::ChangeExtension($file,"pdb")
if(Test-Path -LiteralPath $symbols){Move-Item -LiteralPath $symbols -Destination target/setup-release.pdb -Force}
"$((Get-FileHash $file).Hash)  $(Split-Path $file -Leaf)"|Set-Content -Encoding ascii dist/SHA256SUMS.txt
Copy-Item README.md,CHANGELOG.md,AUDIT.md,VERIFICATION.md dist


& "$PSScriptRoot/notices.ps1"

$zip="Whazzap-0.1.0-x64.zip"
Compress-Archive -Path $file,dist/README.md,dist/THIRD-PARTY-NOTICES.txt,dist/VERIFICATION.md,dist/AUDIT.md,dist/CHANGELOG.md,dist/SHA256SUMS.txt -DestinationPath "dist/$zip" -Force
"$((Get-FileHash "dist/$zip").Hash)  $zip"|Add-Content -Encoding ascii dist/SHA256SUMS.txt
