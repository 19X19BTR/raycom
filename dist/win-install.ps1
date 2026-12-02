# Raycom for Windows — 安装脚本（需要管理员）
# 用法：右键「以管理员身份运行 PowerShell」，然后
#   Set-ExecutionPolicy Bypass -Scope Process -Force; .\install.ps1

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
# 注意：NSIS 在 32 位 PowerShell 里跑本脚本，$env:ProgramFiles 会指向 (x86)，
# 必须优先用 ProgramW6432，否则服务路径和 App 期望的安装目录对不上。
$base = $env:ProgramW6432
if (-not $base) { $base = [Environment]::GetFolderPath('ProgramFiles') }
if (-not $base) { $base = $env:ProgramFiles }
$dir = Join-Path $base 'Raycom'
$service = 'RaycomInput'

function Assert-Admin {
  $id = [Security.Principal.WindowsIdentity]::GetCurrent()
  $p = New-Object Security.Principal.WindowsPrincipal($id)
  if (-not $p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw '请用「以管理员身份运行」打开 PowerShell 再执行本脚本。'
  }
}
Assert-Admin

Write-Host '== 停止旧版本 =='
Stop-ScheduledTask -TaskName 'raycom-ui' -ErrorAction SilentlyContinue
Stop-Service $service -Force -ErrorAction SilentlyContinue
Get-Process Raycom, raycom-backend, raycom-agent -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep 2

Write-Host "== 安装到 $dir =="
New-Item -ItemType Directory -Force -Path $dir | Out-Null
if ($here.TrimEnd('\') -ne $dir.TrimEnd('\')) {
  Get-ChildItem $here -Filter *.exe | ForEach-Object { Copy-Item $_.FullName $dir -Force }
} else {
  Write-Host '（安装包已把文件放在目标目录，跳过复制）'
}
# 校验要求：所有者必须是 Administrators，且只有特权账户可写
icacls $dir /setowner 'BUILTIN\Administrators' /T /C | Out-Null
icacls $dir /inheritance:r /grant 'SYSTEM:(OI)(CI)F' /grant 'Administrators:(OI)(CI)F' /grant 'Users:(OI)(CI)RX' | Out-Null

Write-Host '== 注册服务 =='
# 覆盖更新：不删服务，直接改 binPath 再启动，避免 SCM 的"标记删除"卡住
$bin = '"' + (Join-Path $dir 'raycom-service.exe') + '"'
if (Get-Service $service -ErrorAction SilentlyContinue) {
  Stop-Service $service -Force -ErrorAction SilentlyContinue
  Start-Sleep -Milliseconds 800
} else {
  New-Service -Name $service -BinaryPathName $bin -DisplayName 'Raycom Input' -StartupType Automatic | Out-Null
}
# sc.exe 会把 binPath 的引号吃掉，Raycom 的服务准入要求带引号的绝对路径，
# 所以直接写注册表 ImagePath（"C:\Program Files\Raycom\raycom-service.exe"）。
$svcKey = "HKLM:\SYSTEM\CurrentControlSet\Services\$service"
Set-ItemProperty -Path $svcKey -Name ImagePath -Value $bin
Set-ItemProperty -Path $svcKey -Name Start -Value 2
Set-ItemProperty -Path $svcKey -Name ObjectName -Value 'LocalSystem'
$deadline = (Get-Date).AddSeconds(30)
while ((Get-Date) -lt $deadline) {
  try { Start-Service $service -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 800 }
}
Start-Sleep 2

Write-Host '== 防火墙 =='
Get-NetFirewallRule | Where-Object { $_.DisplayName -match 'Raycom' } | Remove-NetFirewallRule -ErrorAction SilentlyContinue
New-NetFirewallRule -DisplayName 'Raycom - Discovery and QUIC (UDP)' -Direction Inbound -Protocol UDP -LocalPort 47470,47471 -Action Allow -Profile Any | Out-Null
New-NetFirewallRule -DisplayName 'Raycom - Bulk transfer (TCP)' -Direction Inbound -Protocol TCP -LocalPort 47470 -Action Allow -Profile Any | Out-Null

Write-Host '== 登录启动 =='
Unregister-ScheduledTask -TaskName 'raycom-ui' -Confirm:$false -ErrorAction SilentlyContinue
$action = New-ScheduledTaskAction -Execute (Join-Path $dir 'Raycom.exe')
$principal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Highest
Register-ScheduledTask -TaskName 'raycom-ui' -Action $action -Principal $principal -Force | Out-Null

Write-Host '== 启动 =='
Start-ScheduledTask -TaskName 'raycom-ui'
Start-Sleep 5
Get-Service $service | Select-Object Name, Status | Format-Table -AutoSize
Get-Process Raycom, raycom-service -ErrorAction SilentlyContinue | Select-Object Name, Id, SessionId | Format-Table -AutoSize

Write-Host ''
Write-Host '安装完成。托盘/任务栏里会出现 Raycom。'
Write-Host '如果 Windows 弹出防火墙询问，请选「允许」。'
