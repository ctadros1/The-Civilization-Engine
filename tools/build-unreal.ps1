param(
    [string]$Engine = "D:\Program Files\Epic Games\UE_5.8",
    [switch]$Package,
    [switch]$SkipKernel,
    [switch]$LocalAssets,
    [string]$StageDirectory = '',
    [switch]$Rebuild,
    [switch]$StageOnly
)
$ErrorActionPreference = 'Stop'
if ($StageOnly -and (!$Package -or $StageDirectory -notmatch '^[A-Za-z]:[\\/]' -or (Test-Path -LiteralPath $StageDirectory))) {
    throw 'StageOnly requires -Package and a new absolute -StageDirectory.'
}
$root = Split-Path -Parent $PSScriptRoot
$project = Join-Path $root 'unreal\TCE.uproject'
if (-not (Test-Path (Join-Path $Engine 'Engine\Build\BatchFiles\Build.bat'))) {
    throw "Unreal Engine not found at $Engine. Pass -Engine <installation>."
}
$version = Get-Content (Join-Path $Engine 'Engine\Build\Build.version') -Raw | ConvertFrom-Json
if ($version.MajorVersion -ne 5 -or $version.MinorVersion -ne 8 -or $version.PatchVersion -ne 3) {
    throw 'This milestone is pinned to Unreal Engine 5.8.3.'
}
if (-not $SkipKernel) {
    & (Join-Path $PSScriptRoot 'build-kernel-dll.ps1') -TargetDir (Join-Path $root 'unreal\Intermediate\Kernel')
    if ($LASTEXITCODE -ne 0) { throw 'Kernel build failed' }
    Push-Location (Join-Path $root 'web')
    try {
        npm ci
        if ($LASTEXITCODE -ne 0) { throw 'Web dependencies failed' }
        npm run build
        if ($LASTEXITCODE -ne 0) { throw 'Web build failed' }
    } finally { Pop-Location }
}
$buildArgs = @()
if ($Rebuild) { $buildArgs = @('-Rebuild','-ForceRulesCompile','-NoUBTMakefiles') }
$kernelLibrary = Join-Path $root 'dist\tce_kernel\x86_64-pc-windows-msvc\tce_kernel.dll'
$binaryDirectory = Join-Path $root 'unreal\Binaries\Win64'
New-Item -ItemType Directory -Force -Path $binaryDirectory | Out-Null
# Copy explicitly: a clock adjustment must not leave an older library beside a fresh client.
Copy-Item -LiteralPath $kernelLibrary -Destination (Join-Path $binaryDirectory 'tce_kernel.dll') -Force
& (Join-Path $Engine 'Engine\Build\BatchFiles\Build.bat') TCEEditor Win64 Development "-Project=$project" -WaitMutex -NoHotReloadFromIDE @buildArgs
if ($LASTEXITCODE -ne 0) { throw 'Unreal editor build failed' }
# UBT's timestamp-based copies can pair a stale HTML entry point with newer hashed bundles.
# Refresh loose runtime data explicitly, even when source timestamps moved backwards.
foreach ($entry in @(@('web/dist','web'), @('content','content'))) {
    $from = Join-Path $root $entry[0]
    $to = Join-Path $root ('unreal/Data/' + $entry[1])
    New-Item -ItemType Directory -Force -Path $to | Out-Null
    Get-ChildItem -LiteralPath $from -Force | Copy-Item -Destination $to -Recurse -Force
}

& (Join-Path $Engine 'Engine\Binaries\Win64\UnrealEditor-Cmd.exe') $project -run=pythonscript "-script=$root\unreal\Tools\build_assets.py" -unattended -nosplash -nullrhi
if ($LASTEXITCODE -ne 0) { throw 'Unreal asset generation failed' }
& (Join-Path $Engine 'Engine\Binaries\Win64\UnrealEditor-Cmd.exe') $project -run=pythonscript "-script=$root\unreal\Tools\import_thatch.py" -unattended -nosplash -nullrhi
if ($LASTEXITCODE -ne 0) { throw 'Thatch material import failed' }
& (Join-Path $Engine 'Engine\Binaries\Win64\UnrealEditor-Cmd.exe') $project -run=pythonscript "-script=$root\unreal\Tools\import_vegetation.py" -unattended -nosplash -nullrhi
if ($LASTEXITCODE -ne 0) { throw 'Vegetation import failed' }
& (Join-Path $Engine 'Engine\Binaries\Win64\UnrealEditor-Cmd.exe') $project -run=pythonscript "-script=$root\unreal\Tools\import_terrain.py" -unattended -nosplash -nullrhi
if ($LASTEXITCODE -ne 0) { throw 'Terrain material import failed' }
if ($LocalAssets) {
    & (Join-Path $Engine 'Engine\Binaries\Win64\UnrealEditor-Cmd.exe') $project -run=pythonscript "-script=$root\unreal\Tools\import_local_materials.py" -unattended -nosplash -nullrhi
    if ($LASTEXITCODE -ne 0) { throw 'Local material import failed' }
}
if ($Package) {
    $archive = Join-Path $root ('dist\packages\' + [guid]::NewGuid().ToString('N'))
    $localCook = @()
    if ($LocalAssets) { $localCook = @("-CookDir=$root\unreal\Content\LocalAssets") }
    if (-not $StageDirectory) { $StageDirectory = Join-Path $root ('dist\staging\' + [guid]::NewGuid().ToString('N')) }
    if ($Rebuild) {
        & (Join-Path $Engine 'Engine\Build\BatchFiles\Build.bat') TCE Win64 Development "-Project=$project" -WaitMutex @buildArgs
        if ($LASTEXITCODE -ne 0) { throw 'Unreal game rebuild failed' }
    }
    $cookLog = Join-Path $root ('unreal/Saved/Logs/TCE-Cook-' + [guid]::NewGuid().ToString('N') + '.log')
    $archiveArgs = @()
    if (!$StageOnly) { $archiveArgs = @('-archive', "-archivedirectory=$archive") }
    & (Join-Path $Engine 'Engine\Build\BatchFiles\RunUAT.bat') BuildCookRun "-project=$project" -noP4 -platform=Win64 -clientconfig=Development -build -cook -stage -pak "-stagingdirectory=$StageDirectory" @archiveArgs @localCook 2>&1 | Tee-Object -FilePath $cookLog
    if ($LASTEXITCODE -ne 0) { throw 'Unreal packaging failed' }
    # UE can return success after replacing a failed cooked material with its default.
    if (Select-String -LiteralPath $cookLog -Pattern 'Failed to compile Material|Default Material will be used in game|LogShaderCompilers: Error:' -Quiet) {
        throw "Cooked shaders failed; package was not published. Inspect $cookLog"
    }
    # Check the actual deliverable, including hashed chunks from a cached UBT receipt.
    $outputRoot = if ($StageOnly) { $StageDirectory } else { $archive }
    $builtWeb = Join-Path $outputRoot 'Windows/TCE/Data/web'
    $sourceWeb = Join-Path $root 'web/dist'
    if (!(Test-Path -LiteralPath "$sourceWeb/index.html" -PathType Leaf)) { throw 'Missing web build.' }
    foreach ($file in Get-ChildItem -LiteralPath $sourceWeb -Recurse -File) {
        $relative = $file.FullName.Substring($sourceWeb.Length + 1)
        $copy = Join-Path $builtWeb $relative
        if (!(Test-Path -LiteralPath $copy -PathType Leaf) -or
            (Get-FileHash -LiteralPath $copy).Hash -ne (Get-FileHash -LiteralPath $file.FullName).Hash) {
            throw "Missing or stale packaged observer file '$relative'. Rebuild the Unreal target."
        }
    }
    if ($StageOnly) {
        $staged = Join-Path $StageDirectory 'Windows'
        if (!(Test-Path -LiteralPath (Join-Path $staged 'TCE.exe') -PathType Leaf)) { throw "Missing staged executable in $staged" }
        Write-Host "Staged test package: $staged"
        return
    }
    # Never overlay a package: stale IoStore containers can shadow a newer .pak.
    $destination = [IO.Path]::GetFullPath((Join-Path $root 'dist\Unreal\Windows'))
    $source = [IO.Path]::GetFullPath((Join-Path $archive 'Windows'))
    $workspace = [IO.Path]::GetFullPath($root).TrimEnd('\') + '\'
    foreach ($candidate in @($destination, $source)) {
        if (-not $candidate.StartsWith($workspace, [StringComparison]::OrdinalIgnoreCase)) { throw 'Package path outside workspace' }
    }
    if (Get-Process TCE -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($destination + '\', [StringComparison]::OrdinalIgnoreCase) }) {
        throw "Close the running TCE package before publishing. Fresh build retained at $source"
    }
    if (Test-Path -LiteralPath $destination) {
        $worlds = Join-Path $destination 'TCE\Saved\Worlds'
        if (Test-Path -LiteralPath $worlds) {
            $saved = Join-Path $source 'TCE\Saved'
            New-Item -ItemType Directory -Force -Path $saved | Out-Null
            Copy-Item -LiteralPath $worlds -Destination $saved -Recurse
        }
        $backup = Join-Path (Split-Path $destination) ('previous-' + [guid]::NewGuid().ToString('N'))
        if (-not ([IO.Path]::GetFullPath($backup)).StartsWith($workspace, [StringComparison]::OrdinalIgnoreCase)) { throw 'Backup outside workspace' }
        Move-Item -LiteralPath $destination -Destination $backup
    }
    Move-Item -LiteralPath $source -Destination $destination
    Write-Host "Published fresh package: $destination"

}
