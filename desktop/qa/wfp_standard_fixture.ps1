$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Disposable CI only' }
$exe = $env:LITCHI_TEST_TUN_CORE
if (!(Test-Path -LiteralPath $exe)) { throw 'Missing staged core' }
if (Get-Service -Name LitchiTunService -ErrorAction SilentlyContinue) { throw 'Existing TUN service' }
$test = Get-Item -LiteralPath $env:LITCHI_STANDARD_TEST_EXE
$root = Join-Path $env:ProgramData ('LitchiWfpQa-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null
$taskName = 'LitchiWfpQA-' + [Guid]::NewGuid().ToString('N')
$user = 'LitchiWfpQA' + (Get-Random -Minimum 10000 -Maximum 99999)
$password = 'Q!' + [Guid]::NewGuid().ToString('N') + 'a7'
$secure = ConvertTo-SecureString $password -AsPlainText -Force
$token = [Guid]::NewGuid().ToString('N') + [Guid]::NewGuid().ToString('N')
$hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($token))).ToLowerInvariant()
$listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,0)
$listener.Start()
$port = $listener.LocalEndpoint.Port
$listener.Stop()
try {
    New-LocalUser -Name $user -Password $secure -AccountNeverExpires | Out-Null
    $members = Get-LocalGroupMember -SID 'S-1-5-32-545'
    $sid = (Get-LocalUser -Name $user).SID
    if (!($members | Where-Object SID -eq $sid)) { Add-LocalGroupMember -SID 'S-1-5-32-545' -Member $user }
    $account = "$env:COMPUTERNAME\$user"
    & icacls.exe $root /grant "${account}:(OI)(CI)M" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Fixture directory permission failure' }
    Copy-Item -LiteralPath $test.FullName (Join-Path $root 'fixture.exe')
    & $exe tun-service install --auth-hash $hash --port $port
    if ($LASTEXITCODE -ne 0) { throw 'Service setup failure' }
    $script = @'
$ErrorActionPreference='Stop'
$p=[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
if($p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)){ throw 'Test must be non-admin' }
$env:GITHUB_ACTIONS='true'
$env:LITCHI_TEST_TUN_CORE='__CORE__'
$env:LITCHI_STANDARD_TUN_PORT='__PORT__'
$env:LITCHI_STANDARD_TUN_TOKEN='__TOKEN__'
'Standard Windows user confirmed (not Administrator)' | Set-Content -LiteralPath '__ROOT__\result.log'
& '__ROOT__\fixture.exe' real_tun_and_wfp_traffic --ignored --nocapture --test-threads=1 *>> '__ROOT__\result.log'
$LASTEXITCODE | Set-Content -LiteralPath '__ROOT__\exit.txt'
'@
    $script.Replace('__ROOT__',$root).Replace('__CORE__',$exe).Replace('__PORT__',"$port").Replace('__TOKEN__',$token) | Set-Content -LiteralPath (Join-Path $root 'test.ps1')
    $action=New-ScheduledTaskAction -Execute (Get-Command pwsh.exe).Source -Argument ('-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "{0}"' -f (Join-Path $root 'test.ps1'))
    Register-ScheduledTask -TaskName $taskName -Action $action -User $account -Password $password -RunLevel Limited | Out-Null
    Start-ScheduledTask -TaskName $taskName
    $deadline=(Get-Date).AddMinutes(3)
    while (!(Test-Path -LiteralPath (Join-Path $root 'exit.txt')) -and (Get-Date) -lt $deadline) { Start-Sleep -Seconds 2 }
    if (Test-Path -LiteralPath (Join-Path $root 'result.log')) { Get-Content -LiteralPath (Join-Path $root 'result.log') }
    if (!(Test-Path -LiteralPath (Join-Path $root 'exit.txt')) -or (Get-Content -LiteralPath (Join-Path $root 'exit.txt')) -ne '0') {
        throw 'Non-admin TUN/WFP acceptance failed'
    }
} finally {
    if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) {
        Stop-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
        Unregister-ScheduledTask -TaskName $taskName -Confirm:$false
    }
    if (Get-Service -Name LitchiTunService -ErrorAction SilentlyContinue) {
        & $exe tun-service uninstall
        if ($LASTEXITCODE -ne 0) { throw 'Fixture service uninstall failed' }
    }
    if (Get-LocalUser -Name $user -ErrorAction SilentlyContinue) { Remove-LocalUser -Name $user }
    # Runner disposal handles the unique test directory.
}
