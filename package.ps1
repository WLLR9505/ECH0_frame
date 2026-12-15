$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo build --locked --release
if ($LASTEXITCODE) { throw "Cargo build failed" }
$version = (Get-Item target/release/ech0_frame.exe).VersionInfo.ProductVersion
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid application version' }
$outDir = "dist/$version"
New-Item -ItemType Directory -Force $outDir | Out-Null
$archive = "target/ff.zip"
if (!(Test-Path $archive)) {
    Invoke-WebRequest https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip -OutFile $archive
}
if ((Get-FileHash $archive).Hash -ne "B9BBBB3ACECE000CBEEC994F856649354E52C773807841E78908374B24D658FD") {
    throw "Expected FFmpeg 9.1 Essentials. Check the release and its license before updating the hash."
}
Expand-Archive $archive target/ff -Force
Copy-Item target/ff/*/bin/ffmpeg.exe,target/ff/*/bin/ffprobe.exe,target/ff/*/README.txt,target/release/ech0_frame.exe,README.md $outDir
Copy-Item target/ff/*/LICENSE "$outDir/LICENSE-FFmpeg"
$meta = cargo metadata --locked --filter-platform x86_64-pc-windows-msvc --format-version 1 | ConvertFrom-Json
if ($LASTEXITCODE) { throw "Cargo metadata failed" }
& {
    foreach ($p in $meta.packages) {
        if (!$p.source) { continue }
        "=== $($p.name) $($p.version) | $($p.license) | $($p.repository) ==="
        $folder = Split-Path $p.manifest_path
        Get-ChildItem $folder -File | Where-Object Name -Match '^(LICENSE|LICENCE|COPYING|NOTICE|UNLICENSE)' | Get-Content
        if ($p.name -eq 'epaint_default_fonts') { Get-Content "$folder/fonts/*.txt" }
    }
} | Set-Content "$outDir/THIRD-PARTY.txt" -Encoding utf8
$files = 'ech0_frame.exe','ffmpeg.exe','ffprobe.exe','README.txt','README.md','LICENSE-FFmpeg','THIRD-PARTY.txt'
$zip = "ECH0_FRAME-$version-win64.zip"
Compress-Archive -Path ($files | ForEach-Object { "$outDir/$_" }) -DestinationPath $zip -Force
$hash = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLowerInvariant()
"$hash  $zip" | Set-Content "$zip.sha256" -Encoding ascii
