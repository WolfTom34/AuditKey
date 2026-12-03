# Reads Windows EC pre-state only. Never modifies the machine.
# Run on the disposable reference Windows 11 26H2 x64 build 26300.9974.
param(
    [string]$RuleName = "",
    [string]$Out = "reports\v1\acceptance\ec-windows-pre-state.json"
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
New-Item -ItemType Directory -Force -Path (Split-Path $Out) | Out-Null

$cv = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion"
$build = "$((Get-CimInstance Win32_OperatingSystem).BuildNumber).$($cv.UBR)"

$firewall = Get-NetFirewallProfile | Select-Object Name, Enabled
$defender = $null
try {
    $mp = Get-MpComputerStatus
    $defender = [ordered]@{ realTimeProtection = $mp.RealTimeProtectionEnabled }
} catch {
    $defender = [ordered]@{ realTimeProtection = "UNAVAILABLE" }
}
$guest = $null
try {
    $guest = (Get-LocalUser -Name Guest).Enabled
} catch {
    $guest = "UNAVAILABLE"
}
$rule = $null
if ($RuleName -ne "") {
    try {
        $rule = Get-NetFirewallRule -DisplayName $RuleName |
            Select-Object DisplayName, Enabled, Direction, Action
    } catch {
        $rule = "UNAVAILABLE"
    }
}

[ordered]@{
    schema = "AAK-EC-WINDOWS-PRE-STATE-V1"
    build = $build
    expectedBuild = "26300.9974"
    timestampUtc = (Get-Date).ToUniversalTime().ToString("o")
    firewallProfiles = $firewall
    defender = $defender
    guestAccountEnabled = $guest
    inboundRule = $rule
    note = "Read-only pre-state. Apply only on a disposable machine with snapshot/rollback."
} | ConvertTo-Json -Depth 8 | Set-Content -Encoding UTF8 $Out

Write-Output "ec-windows-pre-state=$Out"
