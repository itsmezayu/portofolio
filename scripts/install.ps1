$ErrorActionPreference = 'Stop'
$version = '0.23.6'
$archive = "zola-v$version-x86_64-pc-windows-msvc.zip"
$dir = Join-Path $PSScriptRoot '../.tools'
New-Item -ItemType Directory -Force $dir | Out-Null
$file = Join-Path $dir $archive
Invoke-WebRequest "https://github.com/getzola/zola/releases/download/v$version/$archive" -OutFile $file
if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne '79179284f816febc281adbedb27189806cf22f83e8be4d0fca6835fbeeb09587') {
    throw 'Checksum Zola tidak sesuai.'
}
Expand-Archive -LiteralPath $file -DestinationPath $dir -Force
& (Join-Path $dir 'zola.exe') --version
