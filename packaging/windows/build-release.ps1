# Build a Windows release of RadioPyra: the installer (Inno Setup) and a
# portable ZIP, both in target\dist.
#
#   packaging\windows\build-release.ps1 [-FfmpegDir <dir>] [-Iscc <ISCC.exe>] [-Stage all|app|package|sums]
#   packaging\windows\build-release.ps1 -Program <portable ZIP of the release>
#
# -Program:   do not compile: take the program that GitHub Actions built, from
#             the unsigned portable ZIP of the (draft) release, with its
#             SHA256SUMS.txt in the same folder. For signing on the author's
#             computer (RADIOPYRA_SIGN below); target\dist then also gets the
#             new SHA256SUMS.txt for the whole release.
# -FfmpegDir: the minimal FFmpeg (tools\ffmpeg-min\build.sh), default
#             tools\ffmpeg-min\out.
# -Stage:     all steps (default) or one of them, so that CI can have the
#             files signed in between (SignPath, see release.yml):
#             app = program folder target\dist\RadioPyra, package = portable
#             ZIP and installer from that folder, sums = checksums.
# Three files have to be signed, or Windows with Smart App Control stops
# them: radiopyra.exe, the uninstaller target\dist\uninstaller\*.exe (the
# installer unpacks and runs the same file) and the installer itself.
# In CI: RADIOPYRA_SIGNED=true, then "app" makes the uninstaller to sign.
# Local signing: set RADIOPYRA_SIGN to a command that signs the file given
# as its last argument, e.g. "signtool sign /fd sha256 /a /tr <url> /td sha256".
# Every signature is checked at once; RADIOPYRA_SIGN_TEST=true lets a made-up
# certificate through, to try the steps out.
param(
    [string]$Program = "",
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
$uninstaller = Join-Path $dist "uninstaller"
$signed = $env:RADIOPYRA_SIGN -or $env:RADIOPYRA_SIGNED -eq "true"
$zip = Join-Path $dist "RadioPyra-$version-portable-win64.zip"
$setup = Join-Path $dist "RadioPyra-$version-setup.exe"
$doApp = $Stage -in "all", "app"
$doPackage = $Stage -in "all", "package"
$doSums = $Stage -in "all", "sums"

function Sign($file) {
    if ($env:RADIOPYRA_SIGN) {
        Invoke-Expression "$env:RADIOPYRA_SIGN `"$file`""
        if ($LASTEXITCODE) { throw "signing $file failed" }
        $signature = Get-AuthenticodeSignature -LiteralPath $file
        $untrusted = $signature.Status -eq "UnknownError" -and $env:RADIOPYRA_SIGN_TEST -eq "true"
        if ($signature.Status -ne "Valid" -and -not $untrusted) {
            throw "the signature of $file is not good: $($signature.StatusMessage)"
        }
        # without a timestamp the signature ends together with the certificate
        if (-not $signature.TimeStamperCertificate) { throw "no timestamp in the signature of $file" }
        Write-Host "signed: $(Split-Path $file -Leaf), $($signature.SignerCertificate.Subject)"
    }
}

# Names of the DLLs that a program needs, from its import tables (64-bit PE).
function Get-Imports($file) {
    $b = [IO.File]::ReadAllBytes($file)
    $u32 = { param($at) [BitConverter]::ToUInt32($b, $at) }
    $pe = & $u32 0x3C
    $sections = $pe + 24 + [BitConverter]::ToUInt16($b, $pe + 20)
    # where in the file an address in memory is
    $offset = { param($rva)
        for ($i = 0; $i -lt [BitConverter]::ToUInt16($b, $pe + 6); $i++) {
            $s = $sections + 40 * $i
            $start = & $u32 ($s + 12)
            if ($rva -ge $start -and $rva -lt $start + (& $u32 ($s + 16))) {
                return $rva - $start + (& $u32 ($s + 20))
            }
        }
        throw "damaged file: $file"
    }
    # directory 1: imports; 13: DLLs loaded when first used
    foreach ($d in @{ Dir = 1; Size = 20; Name = 12 }, @{ Dir = 13; Size = 32; Name = 4 }) {
        $rva = & $u32 ($pe + 136 + 8 * $d.Dir)
        if (-not $rva) { continue }
        for ($at = & $offset $rva; $name = & $u32 ($at + $d.Name); $at += $d.Size) {
            $from = & $offset $name
            [Text.Encoding]::ASCII.GetString($b, $from, [Array]::IndexOf($b, [byte]0, [int]$from) - $from)
        }
    }
}

function Invoke-Iscc {
    $options = "/DAppVersion=$version", "/DSourceDir=$app", "/DOutputDir=$dist"
    if ($signed) { $options += "/DUninstallerDir=$uninstaller" }
    & $Iscc @options packaging\windows\radiopyra.iss
}

if ($Program) {
    $Program = (Resolve-Path $Program).Path
    $releaseSums = Join-Path (Split-Path $Program) "SHA256SUMS.txt"
    $name = Split-Path $zip -Leaf
    if ((Split-Path $Program -Leaf) -ne $name) { throw "this is version ${version}: expected $name" }
    if ((Split-Path $Program) -eq $dist) { throw "keep $name outside $dist, the signed one goes there" }
    if (-not (Test-Path $releaseSums)) { throw "no SHA256SUMS.txt of the release beside $name" }
    $sum = (Get-FileHash $Program -Algorithm SHA256).Hash.ToLower()
    if ((Get-Content $releaseSums) -notcontains "$sum  $name") { throw "$name does not match SHA256SUMS.txt" }
} else {
    if (-not $FfmpegDir) { $FfmpegDir = Join-Path $root "tools\ffmpeg-min\out" }
    $FfmpegDir = (Resolve-Path $FfmpegDir).Path
    if (-not (Test-Path "$FfmpegDir\lib\avcodec.lib") -or (Test-Path "$FfmpegDir\bin\avcodec-*.dll")) {
        throw "no static FFmpeg in $FfmpegDir - run tools/ffmpeg-min/build.sh first"
    }
}
$needIscc = $doPackage -or ($doApp -and $signed)
if ($needIscc -and -not $Iscc) {
    $Iscc = @(
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if ($needIscc -and -not $Iscc) { throw "Inno Setup 6 (ISCC.exe) not found" }
Write-Host "RadioPyra $version ($Stage), $($Program ? "program from $Program" : "FFmpeg from $FfmpegDir")"

if ($doApp) {
if (Test-Path -LiteralPath $app) { Remove-Item -LiteralPath $app -Recurse -Force }
if ($Program) {
# 1-2. the program folder as GitHub Actions built it; portable.txt is only for
# the portable ZIP, which gets it again below
Expand-Archive -LiteralPath $Program -DestinationPath $dist
Remove-Item -LiteralPath "$app\portable.txt"
} else {
# 1. the program with the minimal FFmpeg inside
$env:FFMPEG_DIR = $FfmpegDir
# the C runtime goes into the program: a fresh Windows (Windows Sandbox too)
# has no VCRUNTIME140.dll, and without it the program does not start
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --locked -p radiopyra --features ffmpeg-static
if ($LASTEXITCODE) { throw "cargo build failed" }

# 2. the files to ship
New-Item -ItemType Directory -Force "$app\licenses" | Out-Null
Copy-Item target\release\radiopyra.exe $app
Copy-Item LICENSE "$app\LICENSE.txt"
Copy-Item "$FfmpegDir\COPYING.LGPLv2.1" "$app\licenses\FFmpeg-LGPL-2.1.txt"
Copy-Item "packaging\windows\THIRD-PARTY.txt" "$app\licenses\THIRD-PARTY.txt"
Copy-Item "packaging\licenses\LAME-LGPL-2.txt" "$app\licenses\LAME-LGPL-2.txt"
}
# only DLLs that are a part of Windows (a fresh one has no Visual C++ runtime,
# although a developer's computer and CI do)
$foreign = Get-Imports "$app\radiopyra.exe" | Where-Object {
    $_ -notmatch "^(api|ext)-ms-win-" -and
    ($_ -match "^(vcruntime|msvcp|vcomp|concrt)" -or -not (Test-Path "$env:SystemRoot\System32\$_"))
}
if ($foreign) { throw "radiopyra.exe needs files that Windows does not have: $foreign" }
Sign "$app\radiopyra.exe"

# the uninstaller: Inno Setup makes the file, stops and waits for a signature
if (Test-Path -LiteralPath $uninstaller) { Remove-Item -LiteralPath $uninstaller -Recurse -Force }
if ($signed) {
    New-Item -ItemType Directory -Force $uninstaller | Out-Null
    Write-Host "uninstaller (Inno Setup reports an error here on purpose):"
    $output = Invoke-Iscc
    $files = @(Get-ChildItem "$uninstaller\*.e32")
    $global:LASTEXITCODE = 0 # stopping here is no failure
    if ($files.Count -ne 1) { throw "no uninstaller to sign: $($output | Select-Object -Last 3)" }
    # signing tools go by the extension
    $file = Rename-Item $files[0].FullName "$($files[0].BaseName).exe" -PassThru
    Sign $file.FullName
}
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
Get-ChildItem "$uninstaller\*.exe" -ErrorAction SilentlyContinue |
    Rename-Item -NewName { "$($_.BaseName).e32" }
Invoke-Iscc | Where-Object { $_ -match "^(Warning|Error)" }
if ($LASTEXITCODE) { throw "Inno Setup failed" }
Sign $setup
}

if ($doSums) {
# 5. checksums
$sums = Get-ChildItem $setup, $zip | ForEach-Object {
    "{0}  {1}" -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Name
}
Set-Content -Path (Join-Path $dist "SHA256SUMS-win64.txt") -Value $sums -Encoding ascii
if ($Program) {
    # the list of the whole release, with the two signed files in it
    $all = Get-Content $releaseSums | ForEach-Object {
        $line = $_
        ($sums | Where-Object { $_.Substring(66) -eq $line.Substring(66) }) ?? $line
    }
    Set-Content -Path (Join-Path $dist "SHA256SUMS.txt") -Value (($all -join "`n") + "`n") -Encoding ascii -NoNewline
}
Get-ChildItem $setup, $zip | ForEach-Object {
    "{0,-45} {1,6:N2} MB" -f $_.Name, ($_.Length / 1MB)
}
}
