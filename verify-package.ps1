param([Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$base = "Whazzap-$Version-x64"
$expected = @("$base.exe","$base-Setup.exe","$base.zip")
$sums = Get-Content dist/SHA256SUMS.txt
if ($sums.Count -ne 3) { throw 'Jumlah checksum tidak sesuai' }
foreach ($file in $expected) {
    $hash = (Get-FileHash "dist/$file").Hash
    if ($sums -notcontains "$hash  $file") { throw "Checksum tidak cocok untuk $file" }
}
$root = (New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString()))).FullName
Expand-Archive "dist/$base.zip" "$root/package"
foreach ($file in $expected[0..1]) {
    if ((Get-FileHash "$root/package/$file").Hash -ne (Get-FileHash "dist/$file").Hash) {
        throw "Isi ZIP tidak cocok untuk $file"
    }
}
$env:APPDATA = "$root/profile"
$env:LOCALAPPDATA = "$root/local"
$result = 'y' | & "$root/package/$base-Setup.exe"
if (($result -join "`n") -notmatch [regex]::Escape("Whazzap $Version |")) { throw 'Versi installer tidak sesuai' }
$installed = "$root/profile/Microsoft/Windows/Start Menu/Programs/Whazzap/Whazzap.exe"
if ((Get-FileHash $installed).Hash -ne (Get-FileHash "dist/$base.exe").Hash) {
    throw 'EXE hasil instalasi berbeda'
}
Write-Host "Checksum, ZIP dan instalasi Whazzap $Version terverifikasi."
