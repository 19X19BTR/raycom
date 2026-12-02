# Raycom for Windows — 卸载脚本（需要管理员）
$ErrorActionPreference = 'Continue'
$dir = Join-Path $env:ProgramFiles 'Raycom'
$service = 'RaycomInput'

Write-Host '== 停止 =='
Stop-ScheduledTask -TaskName 'raycom-ui' -ErrorAction SilentlyContinue
Unregister-ScheduledTask -TaskName 'raycom-ui' -Confirm:$false -ErrorAction SilentlyContinue
Stop-Service $service -Force -ErrorAction SilentlyContinue
sc.exe delete $service 2>$null | Out-Null
Get-Process Raycom, raycom-backend, raycom-agent, raycom-service -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep 2

Write-Host '== 删除文件 =='
Remove-Item -Recurse -Force $dir -ErrorAction SilentlyContinue
Get-NetFirewallRule | Where-Object { $_.DisplayName -match 'Raycom' } | Remove-NetFirewallRule -ErrorAction SilentlyContinue

Write-Host '== 数据（可选）=='
Remove-Item -Recurse -Force (Join-Path $env:LOCALAPPDATA 'Raycom') -ErrorAction SilentlyContinue

Write-Host '卸载完成。'
