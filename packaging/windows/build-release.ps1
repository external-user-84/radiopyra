# Build a Windows release of RadioPyra: the installer (Inno Setup) and a
# portable ZIP, both in target\dist.
#
#   packaging\windows\build-release.ps1 [-FfmpegDir <dir>] [-Iscc <ISCC.exe>] [-Stage all|app|package|sums]
#
# -FfmpegDir: the minimal FFmpeg (tools\ffmpeg-min\build.sh), default
#             tools\ffmpeg-min\out.
# -Stage:     all steps (default) or one of them, so that CI can have the
#             files signed in between (SignPath, see release.yml):
#             app = program folder target\dist\RadioPyra, package = portable
#             ZIP and installer from that folder, sums = checksums.
# Local signing: set RADIOPYRA_SIGN to a command that signs the file given
# as its last argument, e.g. "signtool sign /fd sha256 /a /tr <url> /td sha256".
param(
    [string]$FfmpegDir = "",
    [string]$Iscc = "",
    [ValidateSet("all", "app", "package", "sums")]
    [string]$Stage = "all"
)
$ErrorActionPreference = "Stop"
$root = Resolve-Path "$PSScriptRoot\..\.."
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"' |
    Select-Object -First 1).Matches[0].Groups[1].Value
$dist = Join-Path $root "target\dist"
$app = Join-Path $dist "RadioPyra"
$zip = Join-Path $dist "RadioPyra-$version-portable-win64.zip"
$setup = Join-Path $dist "RadioPyra-$version-setup.exe"
$doApp = $Stage -in "all", "app"
$doPackage = $Stage -in "all", "package"
$doSums = $Stage -in "all", "sums"

function Sign($file) {
    if ($env:RADIOPYRA_SIGN) {
        Invoke-Expression "$env:RADIOPYRA_SIGN `"$file`""
        if ($LASTEXITCODE) { throw "signing $file failed" }
    }
}

if (-not $FfmpegDir) { $FfmpegDir = Join-Path $root "tools\ffmpeg-min\out" }
$FfmpegDir = (Resolve-Path $FfmpegDir).Path
if (-not (Test-Path "$FfmpegDir\include\libavcodec\avcodec.h")) {
    throw "no FFmpeg in $FfmpegDir - run tools/ffmpeg-min/build.sh first"
}
if ($doPackage -and -not $Iscc) {
    $Iscc = @(
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if ($doPackage -and -not $Iscc) { throw "Inno Setup 6 (ISCC.exe) not found" }
Write-Host "RadioPyra $version ($Stage), FFmpeg from $FfmpegDir"

if ($doApp) {
# 1. the program, linked against the minimal FFmpeg
$env:FFMPEG_DIR = $FfmpegDir
cargo build --release --locked -p radiopyra
if ($LASTEXITCODE) { throw "cargo build failed" }

# 2. the files to ship
if (Test-Path -LiteralPath $app) { Remove-Item -LiteralPath $app -Recurse -Force }
New-Item -ItemType Directory -Force "$app\licenses" | Out-Null
Copy-Item target\release\radiopyra.exe $app
foreach ($lib in "avcodec", "avformat", "avutil", "swresample") {
    $dll = Get-ChildItem "$FfmpegDir\bin\$lib-*.dll" | Select-Object -First 1
    if (-not $dll) { throw "missing $lib DLL in $FfmpegDir\bin" }
    Copy-Item $dll.FullName $app
}
Copy-Item LICENSE "$app\LICENSE.txt"
Copy-Item "$FfmpegDir\COPYING.LGPLv2.1" "$app\licenses\FFmpeg-LGPL-2.1.txt"
Copy-Item "packaging\windows\THIRD-PARTY.txt" "$app\licenses\THIRD-PARTY.txt"
Copy-Item "packaging\licenses\LAME-LGPL-2.txt" "$app\licenses\LAME-LGPL-2.txt"
Get-ChildItem "$app\*.exe", "$app\*.dll" | ForEach-Object { Sign $_.FullName }
}

if ($doPackage) {
if (-not (Test-Path "$app\radiopyra.exe")) { throw "no program in $app - run -Stage app first" }
# 3. portable ZIP: portable.txt keeps settings in a "data" folder beside it
$portable = Join-Path $dist "portable-staging\RadioPyra"
if (Test-Path -LiteralPath "$dist\portable-staging") {
    Remove-Item -LiteralPath "$dist\portable-staging" -Recurse -Force
}
New-Item -ItemType Directory -Force $portable | Out-Null
Copy-Item "$app\*" $portable -Recurse
Set-Content -Path "$portable\portable.txt" -Encoding utf8 -Value @(
    "RadioPyra w trybie przenośnym: ustawienia, ulubione i baza stacji są w folderze 'data' obok programu.",
    "Usuń ten plik, aby używać folderu %APPDATA%\RadioPyra.",
    "",
    "Portable mode: settings, favourites and the station database live in the 'data' folder next to the program.",
    "Delete this file to use %APPDATA%\RadioPyra instead."
)
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip }
Compress-Archive -Path $portable -DestinationPath $zip -CompressionLevel Optimal
Remove-Item -LiteralPath "$dist\portable-staging" -Recurse -Force

# 4. installer (not /Q: that hides warnings too, such as a message missing
# in our own translation)
& $Iscc "/DAppVersion=$version" "/DSourceDir=$app" "/DOutputDir=$dist" packaging\windows\radiopyra.iss |
    Where-Object { $_ -match "^(Warning|Error)" }
if ($LASTEXITCODE) { throw "Inno Setup failed" }
Sign $setup
}

if ($doSums) {
# 5. checksums
$sums = Get-ChildItem $setup, $zip | ForEach-Object {
    "{0}  {1}" -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Name
}
Set-Content -Path (Join-Path $dist "SHA256SUMS-win64.txt") -Value $sums -Encoding ascii
Get-ChildItem $setup, $zip | ForEach-Object {
    "{0,-45} {1,6:N2} MB" -f $_.Name, ($_.Length / 1MB)
}
}
