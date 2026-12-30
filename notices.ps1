$ErrorActionPreference="Stop"
$metadata=cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json -Depth 100
if($LASTEXITCODE){throw "Metadata gagal"}
$writer=[IO.StreamWriter]::new((Join-Path $PWD 'dist/THIRD-PARTY-NOTICES.txt'),$false,[Text.Encoding]::UTF8)
try {
 foreach($crate in $metadata.packages | Where-Object { $_.source -or $_.name -eq 'iced_graphics' } | Sort-Object name,version){
  $writer.WriteLine("==== $($crate.name) $($crate.version) | $($crate.license) ====")
  $writer.WriteLine("https://crates.io/crates/$($crate.name)/$($crate.version)")
  $dir=Split-Path $crate.manifest_path
  $files=Get-ChildItem -LiteralPath $dir -File|Where-Object Name -Match '^(LICENSE|LICENCE|COPYING|NOTICE|COPYRIGHT|OFL)([._-].*)?$'
  foreach($file in $files){$writer.WriteLine([IO.File]::ReadAllText($file.FullName))}
 }
}finally{$writer.Dispose()}
"Font UI dari Google Fonts (Commissioner, Red Hat Display, Spline Sans Mono), varian statis. Ikon dari Google Material Symbols Outlined, subset untuk Whazzap. Lisensi asli berikut."|Add-Content dist/THIRD-PARTY-NOTICES.txt
Get-ChildItem assets/*-LICENSE.txt|ForEach-Object {Get-Content $_.FullName -Raw|Add-Content dist/THIRD-PARTY-NOTICES.txt}
