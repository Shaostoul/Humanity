# Installs the "HumanityOS Release Pickup" scheduled task (2026-12-15): every hour, silently, runs
#   node scripts/archive-build.js --from-release --when-idle
# so the copy of HumanityOS the operator launches takes each new release by itself once the
# Windows PC no longer compiles (development on the Linux laptop, docs/ai/linux-dev-box.md,
# "Delivering to the Windows PC"). Each run asks GitHub for the newest release's tag and does
# nothing unless that release is newer than his copy and no HumanityOS game runs from this
# folder; then it fast-forwards this checkout (data/ must match the program), downloads the
# release's Windows exe over plain HTTPS and archives it the way `just deliver` does. It never
# closes a program, never compiles, never resets a checkout, and needs no GitHub sign-in.
# One line a run goes to %LOCALAPPDATA%\HumanityOS\release-pickup.log.
#
# Needs admin (a UAC prompt): the task runs with LogonType S4U ("run whether the user is logged
# on or not") and Hidden, the only combination that does not flash a console window over whatever
# the operator is doing (as the disk guard and the relay backup pull do).
#
# Run it with `just install-release-pickup`. Running it again replaces the task.
# Remove it with: Unregister-ScheduledTask -TaskName 'HumanityOS Release Pickup'

$ErrorActionPreference = 'Stop'
$name = 'HumanityOS Release Pickup'
$repo = Split-Path -Parent $PSScriptRoot
$script = Join-Path $PSScriptRoot 'archive-build.js'
$node = (Get-Command node -ErrorAction Stop).Source
# The run fast-forwards the checkout with git, found on PATH as the task sees it.
$null = Get-Command git -ErrorAction Stop

$action = New-ScheduledTaskAction -Execute $node -Argument ('"' + $script + '" --from-release --when-idle') -WorkingDirectory $repo
# Every hour, every day: a daily trigger repeating hourly for a day (the form Windows PowerShell
# 5.1 accepts; an "indefinitely" duration does not register). 25 past, apart from the disk guard.
$trigger = New-ScheduledTaskTrigger -Daily -At '00:25'
$trigger.Repetition = (New-ScheduledTaskTrigger -Once -At '00:25' -RepetitionInterval (New-TimeSpan -Hours 1) -RepetitionDuration (New-TimeSpan -Days 1)).Repetition
$settings = New-ScheduledTaskSettingsSet -StartWhenAvailable -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -RunOnlyIfNetworkAvailable -ExecutionTimeLimit (New-TimeSpan -Hours 1) -MultipleInstances IgnoreNew
$settings.Hidden = $true
$principal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType S4U -RunLevel Limited

Register-ScheduledTask -TaskName $name -Action $action -Trigger $trigger -Settings $settings -Principal $principal -Force | Out-Null
Start-ScheduledTask -TaskName $name
Start-Sleep -Seconds 20
$info = Get-ScheduledTaskInfo -TaskName $name
Write-Host ("Installed '{0}': last result {1}, next run {2}" -f $name, $info.LastTaskResult, $info.NextRunTime)
Write-Host '(0 is done; 267009 means its first run is still going: a delivery downloads about 150 MB.)'
$log = Join-Path $env:LOCALAPPDATA 'HumanityOS\release-pickup.log'
if (Test-Path $log) { Write-Host 'Its log says:'; Get-Content $log -Tail 3 }
Start-Sleep -Seconds 5
