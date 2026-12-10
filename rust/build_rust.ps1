$ErrorActionPreference = "Stop"
$root = "D:\Codes\ishin_trainer\rust"
$bat = Join-Path $root "cargow.bat"
$dist = "D:\Codes\ishin_trainer\dist_rust"
New-Item -ItemType Directory -Force $dist | Out-Null

Write-Host "=== building merged trainer (Steam + Xbox) ==="
& cmd /c "`"$bat`" build --release"
if ($LASTEXITCODE -ne 0) { throw "build failed" }

$out = Join-Path $dist "IshinTrainer.exe"
Copy-Item (Join-Path $root "target\release\ishin_trainer.exe") $out -Force
Write-Host "    -> $out"

# 合并后不再需要两份旧产物
foreach ($old in @("IshinTrainer-Steam.exe", "IshinTrainer-Xbox.exe")) {
    $p = Join-Path $dist $old
    if (Test-Path $p) {
        Remove-Item $p -Force
        Write-Host "    removed stale $old"
    }
}

Write-Host ""
Get-ChildItem $dist | Format-Table Name, Length, LastWriteTime -AutoSize
