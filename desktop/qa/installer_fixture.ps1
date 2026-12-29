# Actual installer and SCM acceptance, only on a disposable Windows runner.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Disposable CI only' }
if (Get-Service -Name LitchiTunService -ErrorAction SilentlyContinue) { throw 'Existing service' }
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$startupName = 'LitchiPreview'
function Read-Startup {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\Microsoft\Windows\CurrentVersion\Run')
    if ($null -eq $key) { return $null }
    try { return $key.GetValue($startupName, $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames) }
    finally { $key.Dispose() }
}
function Find-InstanceListener {
    Get-NetTCPConnection -State Listen | Where-Object { $_.LocalAddress -eq '127.0.0.1' -and $_.LocalPort -eq 54891 }
}
if ($null -ne (Read-Startup)) { throw 'Existing preview startup' }
$package = @(Get-ChildItem 'desktop/src-tauri/target/release/bundle/nsis' -Filter '*.exe')
if ($package.Count -ne 1) { throw "Expected exactly one NSIS installer, got $($package.Count)" }
$dir = Join-Path $env:ProgramFiles 'Litchi Preview'
if (Test-Path $dir) { throw 'Existing preview installation' }
$app = Join-Path $dir 'litchi-desktop-preview.exe'
$core = Join-Path $dir 'litchi-core.exe'
$uninstall = Join-Path $dir 'uninstall.exe'
function Invoke-Installer([string]$file, [string[]]$arguments) {
    # NSIS uninstall.exe copies itself to a temporary child and exits.
    # Wait for the whole process tree, not just the original stub. The CI
    # step's timeout bounds the wait; artifact checks below remain mandatory.
    Write-Host "Starting installer phase: $([IO.Path]::GetFileName($file))"
    $process = Start-Process -FilePath $file -ArgumentList $arguments -PassThru -Wait
    if ($process.ExitCode -ne 0) { throw "Installer failed ($($process.ExitCode)): $file" }

}
function Assert-Installed {
    foreach ($file in @($app, $core, $uninstall, (Join-Path $dir 'wintun.dll'))) {
        if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Installed resource missing: $file" }
    }
    foreach ($name in @('litchi-core.exe','wintun.dll')) {
        $actual = (Get-FileHash -LiteralPath (Join-Path $dir $name)).Hash
        $expected = (Get-FileHash -LiteralPath "desktop/src-tauri/binaries/$name").Hash
        if ($actual -ne $expected) { throw "Installed resource differs: $name" }
    }
    & $core version
    if ($LASTEXITCODE -ne 0) { throw 'Installed core could not run' }
}
function Assert-Uninstalled {
    # No reboot-pending or orphaned binaries count as a successful uninstall.
    $remaining = @($app, $core, (Join-Path $dir 'wintun.dll'), $uninstall) | Where-Object { Test-Path -LiteralPath $_ }
    if ($remaining) {
        Get-ChildItem -LiteralPath $dir -ErrorAction SilentlyContinue | Select-Object Name, Length | Format-Table | Out-String | Write-Host
        throw "Preview files remain after uninstaller tree exited: $($remaining -join ', ')"
    }
}
function Wait-ServiceAbsent {
    for ($i=0; $i -lt 40; $i++) {
        if (!(Get-Service -Name LitchiTunService -ErrorAction SilentlyContinue)) { return }
        Start-Sleep -Milliseconds 250
    }
    throw 'TUN service still exists'
}
# Default install directory must be Program Files without an explicit /D override.
$gui = $null
try {
    Invoke-Installer $package[0].FullName @('/S')
    Assert-Installed
    # Fresh application, no user state, no live backend. Launch installed
    # native WebView2 and verify the instance opens then exits normally.
    $gui = Start-Process -FilePath $app -PassThru
    $deadline = [DateTime]::UtcNow.AddSeconds(45)
    do {
        Start-Sleep -Milliseconds 500
        $gui.Refresh()
        if ($gui.HasExited) { throw "Installed GUI exited immediately ($($gui.ExitCode))" }
        $listener = Find-InstanceListener
    } until (($gui.MainWindowHandle -ne 0 -and $listener.OwningProcess -eq $gui.Id) -or [DateTime]::UtcNow -ge $deadline)
    if ($gui.MainWindowHandle -eq 0 -or $listener.OwningProcess -ne $gui.Id) { throw 'Installed GUI did not initialize' }
    Write-Host 'Installed GUI window and owned loopback instance initialized.'
    if (!$gui.CloseMainWindow() -or !$gui.WaitForExit(20000) -or $gui.ExitCode -ne 0) { throw 'Installed GUI did not exit normally' }
    if (Find-InstanceListener) { throw 'GUI lease remained after exit' }
    Write-Host 'Installed GUI exited normally; instance lease cleared.'
    # Run actual installed core service, not a manually staged binary.
    & $core tun-service install --auth-hash ('a'*64) --port 49123
    if ($LASTEXITCODE -ne 0) { throw 'Installed TUN service installation failed' }
    $svc = Get-CimInstance Win32_Service -Filter "Name='LitchiTunService'"
    Write-Host 'Installed TUN service registered.'
    if ($svc.PathName -ne ('"{0}" tun-service run' -f $core)) { throw 'Installed service image mismatch' }
    if (!(Test-Path $runKey)) { New-Item -Path $runKey -Force | Out-Null }
    New-ItemProperty -Path $runKey -Name $startupName -PropertyType String -Value ('"{0}" --silent' -f $app) -Force | Out-Null
    Invoke-Installer $uninstall @('/S')
    Wait-ServiceAbsent
    Assert-Uninstalled
    if ($null -ne (Read-Startup)) { throw 'Owned startup entry remained' }
    Write-Host 'Owned-service uninstall removed all package files and startup entry.'
    # Reinstall/uninstall with foreign legacy service and foreign startup
    # values, verify neither is touched.
    Invoke-Installer $package[0].FullName @('/S')
    Assert-Installed
    $foreign = "$env:SystemRoot\System32\cmd.exe /c exit"
    New-Service -Name LitchiTunService -BinaryPathName $foreign -StartupType Manual | Out-Null
    New-ItemProperty -Path $runKey -Name $startupName -PropertyType String -Value 'foreign fixture' -Force | Out-Null
    Invoke-Installer $uninstall @('/S')
    $svc = Get-CimInstance Win32_Service -Filter "Name='LitchiTunService'"
    if (!$svc -or $svc.PathName -ne $foreign) { throw 'Uninstaller modified foreign service' }
    if ((Read-Startup) -ne 'foreign fixture') { throw 'Uninstaller modified foreign startup' }
    Assert-Uninstalled
    Write-Host 'Actual NSIS default Program Files installation, GUI startup/exit, owned TUN and autostart removal, and foreign ownership preservation passed.'
} finally {
    if ($gui -and !$gui.HasExited) { $null = $gui.CloseMainWindow(); $null = $gui.WaitForExit(10000) }
    $svc = Get-CimInstance Win32_Service -Filter "Name='LitchiTunService'"
    if ($svc -and $svc.PathName -eq "$env:SystemRoot\System32\cmd.exe /c exit") { sc.exe delete LitchiTunService | Out-Null }
    elseif ($svc -and $svc.PathName -eq ('"{0}" tun-service run' -f $core) -and (Test-Path $core)) { & $core tun-service uninstall }
    $entry = Read-Startup
    if ($entry -eq 'foreign fixture' -or $entry -eq ('"{0}" --silent' -f $app)) { Remove-ItemProperty -Path $runKey -Name $startupName }
    if (Test-Path $uninstall) { Invoke-Installer $uninstall @('/S') }
}
