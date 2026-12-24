# deploy.ps1
param(
    [string]$BinaryName = "lnk_menu",
    [string]$TargetDir = "C:\Opt\lnkmenu"
)

$ErrorActionPreference = "Stop"

$exeName = "$BinaryName.exe"
$sourcePath = Join-Path $PSScriptRoot "target\release\$exeName"
$destPath = Join-Path $TargetDir $exeName
$cargo = "c:\\Users\\boris\\.cargo\\bin\\cargo.exe"

Write-Host "=== Building ===" -ForegroundColor Cyan
& $cargo build --release
if ($LASTEXITCODE -ne 0)
{
    throw "cargo build failed"
}

# 1. Находим и останавливаем процесс
$proc = Get-Process -Name $BinaryName -ErrorAction SilentlyContinue

if ($proc)
{
    Write-Host "Stopping process $( $proc.Id )..." -ForegroundColor Yellow
    $proc | Stop-Process -Force

    # Ждём, пока файл реально освободится (важно!)
    $timeout = 15
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    while ($sw.Elapsed.TotalSeconds -lt $timeout)
    {
        try
        {
            # Пытаемся открыть файл на запись — если получилось, значит он свободен
            $fs = [System.IO.File]::Open($destPath, 'Open', 'ReadWrite', 'None')
            $fs.Close()
            break
        }
        catch
        {
            Start-Sleep -Milliseconds 200
        }
    }

    if ($sw.Elapsed.TotalSeconds -ge $timeout)
    {
        throw "File is still locked after $timeout seconds"
    }
}
else
{
    Write-Host "Process not running" -ForegroundColor DarkGray
}

# 2. Создаём целевой каталог при необходимости
if (-not (Test-Path $TargetDir))
{
    New-Item -ItemType Directory -Path $TargetDir | Out-Null
}

# 3. Копируем
Write-Host "Copying $sourcePath → $destPath" -ForegroundColor Cyan
Copy-Item -Path $sourcePath -Destination $destPath -Force

# 4. Запускаем
Write-Host "Starting $destPath..." -ForegroundColor Green
Start-Process -FilePath $destPath -WorkingDirectory $TargetDir

Write-Host "Done." -ForegroundColor Green