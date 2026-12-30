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
$installer = "$root/package/$base-Setup.exe"
for ($attempt = 0; $attempt -lt 2; $attempt++) {
    $setup = Start-Process $installer -ArgumentList '--silent' -Wait -PassThru
    if ($setup.ExitCode -ne 0) { throw "Installer gagal dengan kode $($setup.ExitCode)" }
}
$installed = "$root/profile/Microsoft/Windows/Start Menu/Programs/Whazzap/Whazzap.exe"
if ((Get-FileHash $installed).Hash -ne (Get-FileHash "dist/$base.exe").Hash) {
    throw 'EXE hasil instalasi berbeda'
}
$app = Start-Process $installed -PassThru
try {
    Start-Sleep -Seconds 4
    $app.Refresh()
    if ($app.HasExited) { throw "Whazzap berhenti saat startup dengan kode $($app.ExitCode)" }
} finally {
    if (!$app.HasExited -and (!$app.CloseMainWindow() -or !$app.WaitForExit(5000))) { $app.Kill() }
}
Write-Host "Checksum, ZIP, instalasi ulang dan startup Whazzap $Version terverifikasi."
