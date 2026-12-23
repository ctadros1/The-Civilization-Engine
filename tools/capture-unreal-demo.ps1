param([string]$FFmpeg = 'ffmpeg', [string]$SourceVideo = '', [int]$TimeoutSeconds = 240,
    [ValidateSet('M2','GroundCover','Lighting','Water')][string]$Scene = 'M2',
    [ValidateRange(.1,600)][double]$Rate = 1,
    [ValidateRange(5,180)][int]$CaptureSeconds = 10,
    [switch]$AtmosphericLighting,
    [string]$Snapshot = '',
    [switch]$WindOnlyWater,
    [ValidateRange(1,1.25)][double]$WaterRefraction = 1.06,
    [string]$PackageDirectory = '')
$ErrorActionPreference = 'Stop'
if ($Snapshot -and ($Scene -notin @('Lighting','Water') -or $SourceVideo)) {
    throw '-Snapshot requires a live Lighting or Water capture without -SourceVideo.'
}
if ($WindOnlyWater -and $Scene -ne 'Water') { throw '-WindOnlyWater requires a Water capture.' }
if ($PSBoundParameters.ContainsKey('WaterRefraction') -and $Scene -ne 'Water') { throw '-WaterRefraction requires a Water capture.' }
$encoder = Get-Command $FFmpeg -ErrorAction SilentlyContinue
if (-not $encoder) { throw 'FFmpeg was not found. Supply -FFmpeg with the installed encoder path before capturing.' }
$FFmpeg = $encoder.Source
$root = Split-Path -Parent $PSScriptRoot
if (!$PackageDirectory) { $PackageDirectory = Join-Path $root 'dist/Unreal/Windows' }
$exe = Join-Path $PackageDirectory 'TCE.exe'
if (-not $SourceVideo -and -not (Test-Path $exe)) { throw 'Build the Windows package first.' }
$run = Join-Path $root ('recordings\m2-capture\' + [guid]::NewGuid().ToString('N'))
$frames = Join-Path $run 'frames'
New-Item -ItemType Directory -Path $frames -Force | Out-Null
if ($Snapshot) {
    $Snapshot = (Resolve-Path -LiteralPath $Snapshot).Path
    $hostExe = Join-Path $root 'unreal\Intermediate\Kernel\dll\civ-host.exe'
    if (-not (Test-Path -LiteralPath $hostExe)) { throw 'Build the current civ-host with the dll profile before capturing a save.' }
    & $hostExe save verify $Snapshot
    if ($LASTEXITCODE -ne 0) { throw 'Capture source save failed verification.' }
    $info = & $hostExe save info $Snapshot
    if ($LASTEXITCODE -ne 0) { throw 'Could not inspect capture source save.' }
    $worldLine = $info | Select-String '^world\s+.*\(([0-9a-f]{32})\)$' | Select-Object -First 1
    if (-not $worldLine) { throw 'Capture source has no world identity.' }
    $copyDirectory = Join-Path $run ('worlds\' + $worldLine.Matches[0].Groups[1].Value)
    New-Item -ItemType Directory -Force -Path $copyDirectory | Out-Null
    Copy-Item -LiteralPath $Snapshot -Destination $copyDirectory
    $info | Set-Content -LiteralPath (Join-Path $run 'source-save-info.txt')
}
if ($SourceVideo) {
    $inputArguments = @('-i',(Resolve-Path -LiteralPath $SourceVideo).Path)
} else {
$arguments = @('-windowed','-ResX=1920','-ResY=1080','-unattended','-TCEDemo','-TCEDemoRun','-TCEDemoExit',
    '-TCEDemoImage=M2Capture.png','-log=M2Capture.log',"-TCEDemoFrames=$frames","-TCESaves=$run\worlds")
$arguments += "-TCEDemoRate=$($Rate.ToString([Globalization.CultureInfo]::InvariantCulture))"
$arguments += "-TCEDemoCaptureSeconds=$CaptureSeconds"
if ($AtmosphericLighting) { $arguments += '-TCEAtmosphericLighting' }
if ($Scene -eq 'GroundCover') {
    $arguments += @('-TCEDemoDays=100','-TCEDemoHour=13','-TCESeed=12','-TCEDemoGroundCover','-TCEDemoZoom=600')
}
if ($Scene -in @('Lighting','Water')) {
    $arguments += $(if ($Scene -eq 'Water') { '-TCEDemoRiver' } else { '-TCEDemoWoodland' })
    if ($Snapshot) { $arguments += @('-TCEDemoLoad','-TCEDemoSnapshot') }
    else { $arguments += @('-TCEDemoDays=100','-TCEDemoHour=13','-TCESeed=12') }
}
if ($WindOnlyWater) { $arguments += '-TCEWindOnlyWater' }
if ($PSBoundParameters.ContainsKey('WaterRefraction')) {
    $arguments += "-TCENormalRefraction=$($WaterRefraction.ToString([Globalization.CultureInfo]::InvariantCulture))"
}
$quotedArguments = $arguments | ForEach-Object { '"' + $_ + '"' }
$process = Start-Process -FilePath $exe -ArgumentList $quotedArguments -WindowStyle Hidden -PassThru
try { Wait-Process -Id $process.Id -Timeout $TimeoutSeconds -ErrorAction Stop }
catch { Stop-Process -Id $process.Id -ErrorAction SilentlyContinue; throw 'Unreal capture timed out.' }
$process.Refresh()
if ($process.ExitCode -ne 0) { throw 'Unreal capture failed.' }
Copy-Item -LiteralPath (Join-Path $PackageDirectory 'TCE/Saved/Logs/M2Capture.log') -Destination $run
$captureLog = Get-Content -LiteralPath (Join-Path $run 'M2Capture.log') -Raw
if ($captureLog -match 'TCE_DEMO_LOAD_FAILED') { throw 'Unreal could not load the capture world.' }
if ($Snapshot -and $captureLog -notmatch 'TCE_DEMO_SOURCE saved_world') { throw 'Unreal did not capture the requested saved world.' }
if ($Scene -eq 'Water' -and $captureLog -notmatch 'TCE_DEMO_RIVER_FOCUS x=') { throw 'No flowing kernel river was available for the capture.' }
$clockSamples = [regex]::Matches($captureLog, 'TCE_DEMO_CAPTURE frame=\d+ elapsed=[\d.]+ kernel_minute=([\d.]+)')
if ($clockSamples.Count -lt 2 -or
    [double]::Parse($clockSamples[-1].Groups[1].Value,[Globalization.CultureInfo]::InvariantCulture) -le
    [double]::Parse($clockSamples[0].Groups[1].Value,[Globalization.CultureInfo]::InvariantCulture)) {
    throw 'The captured simulation did not advance.'
}
$images = @(Get-ChildItem -LiteralPath $frames -Filter 'frame*.jpg' | Sort-Object Name)
if ($images.Count -lt 60) { throw 'Unreal did not produce enough capture frames.' }
# Preserve the observed wall-clock pacing. Capture is separate from the performance gate.
$concat = [Collections.Generic.List[string]]::new()
$concat.Add('ffconcat version 1.0')
for ($i=0; $i -lt $images.Count; $i++) {
    $concat.Add("file '$($images[$i].Name)'")
    $duration = .1
    if ($i+1 -lt $images.Count) { $duration = [Math]::Max(.001,($images[$i+1].LastWriteTimeUtc-$images[$i].LastWriteTimeUtc).TotalSeconds) }
    $concat.Add('duration ' + $duration.ToString('F6',[Globalization.CultureInfo]::InvariantCulture))
}
$concat.Add("file '$($images[-1].Name)'")
$concat | Set-Content -LiteralPath (Join-Path $frames 'frames.txt') -Encoding utf8NoBOM
$inputArguments = @('-f','concat','-safe','0','-i','frames.txt')
}
Copy-Item -LiteralPath 'C:\Windows\Fonts\seguisb.ttf' -Destination (Join-Path $frames 'font.ttf')
$output = Join-Path $root 'demos\m2\m2-first-light.mp4'
$rawOutput = Join-Path $root 'demos\m2\m2-first-light-raw.mp4'
$filter = "fps=30,scale=1920:1080,drawtext=fontfile=font.ttf:text='M2 | First light in Unreal':x=40:y=h-100:fontsize=34:fontcolor=white:box=1:boxcolor=0x101c25@0.8:boxborderw=12:enable='lt(t,3)',drawtext=fontfile=font.ttf:text='A kernel-lived village after 90 days':x=40:y=h-100:fontsize=28:fontcolor=white:box=1:boxcolor=0x101c25@0.8:boxborderw=12:enable='between(t,3,6)',drawtext=fontfile=font.ttf:text='Follow camera | Hearth light uses household fuel':x=40:y=h-100:fontsize=28:fontcolor=white:box=1:boxcolor=0x101c25@0.8:boxborderw=12:enable='gt(t,6)'"
if ($Scene -eq 'GroundCover') {
    $output = Join-Path $root 'demos\m3\m3-ground-cover.mp4'
    $rawOutput = Join-Path $run 'ground-cover-raw.mp4'
    $filter = "fps=30,scale=1920:1080,drawtext=fontfile=font.ttf:text='M3 | Ground cover in a lived world':x=40:y=h-100:fontsize=34:fontcolor=white:box=1:boxcolor=0x101c25@0.8:boxborderw=12:enable='lt(t,3)',drawtext=fontfile=font.ttf:text='Reported weather drives grass bend and seasonal color':x=40:y=h-100:fontsize=28:fontcolor=white:box=1:boxcolor=0x101c25@0.8:boxborderw=12:enable='between(t,3,6)',drawtext=fontfile=font.ttf:text='PCG respects water, buildings and field clearance':x=40:y=h-100:fontsize=28:fontcolor=white:box=1:boxcolor=0x101c25@0.8:boxborderw=12:enable='gt(t,6)'"
}
if ($Scene -in @('Lighting','Water')) {
    # Keep experimental output separate from accepted milestone showcases.
    $output = Join-Path $run ($Scene.ToLowerInvariant() + '.mp4')
    $rawOutput = Join-Path $run ($Scene.ToLowerInvariant() + '-raw.mp4')
    $filter = 'fps=30,scale=1920:1080'
}
Push-Location $frames
try {
    if (-not $SourceVideo) {
        & $FFmpeg -y -hide_banner -loglevel warning @inputArguments -vf 'fps=30,scale=1920:1080' -c:v libx264 -preset medium -crf 18 -pix_fmt yuv420p -movflags +faststart $rawOutput
        if ($LASTEXITCODE -ne 0) { throw 'Source video encoding failed.' }
    }
    & $FFmpeg -y -hide_banner -loglevel warning @inputArguments -vf $filter -c:v libx264 -preset medium -crf 19 -pix_fmt yuv420p -movflags +faststart $output
    if ($LASTEXITCODE -ne 0) { throw 'Video encoding failed.' }
} finally { Pop-Location }
Write-Host "Video: $output. Working files: $run"
