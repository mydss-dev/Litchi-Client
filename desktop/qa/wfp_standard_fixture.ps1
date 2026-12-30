$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Disposable CI only' }
$exe = $env:LITCHI_TEST_TUN_CORE
if (!(Test-Path -LiteralPath $exe)) { throw 'Missing staged core' }
if (Get-Service -Name LitchiTunService -ErrorAction SilentlyContinue) { throw 'Existing TUN service' }
$test = Get-Item -LiteralPath $env:LITCHI_STANDARD_TEST_EXE
$root = Join-Path $env:ProgramData ('LitchiWfpQa-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null
$process = $null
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
# CreateProcessWithLogonW can inherit the runner account's TEMP/TMP.
# Restrict test scratch to this account's explicitly granted fixture directory.
$env:TEMP='__ROOT__'
$env:TMP='__ROOT__'
$env:RUST_BACKTRACE='1'
'Standard Windows user confirmed (not Administrator)' | Set-Content -Encoding Unicode -LiteralPath '__ROOT__\result.log'
$ErrorActionPreference='Continue'
& '__ROOT__\fixture.exe' real_tun_and_wfp_traffic --ignored --nocapture --test-threads=1 *>> '__ROOT__\result.log'
$LASTEXITCODE | Set-Content -LiteralPath '__ROOT__\exit.txt'
'@
    $script.Replace('__ROOT__',$root).Replace('__CORE__',$exe).Replace('__PORT__',"$port").Replace('__TOKEN__',$token) | Set-Content -LiteralPath (Join-Path $root 'test.ps1')
    # Run directly under a newly created regular account, not via Task Scheduler
    # (hosted runners may deny batch logon). Load its profile for DPAPI.
    $credential = [PSCredential]::new($account, $secure)
    $shell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    $arguments = '-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "{0}"' -f (Join-Path $root 'test.ps1')
    $process = Start-Process -FilePath $shell -Credential $credential -LoadUserProfile -ArgumentList $arguments -WorkingDirectory $root -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $root 'shell.stdout') -RedirectStandardError (Join-Path $root 'shell.stderr')
    if (!$process.WaitForExit(180000)) { throw 'Standard user process timed out' }
    Write-Output "Standard user process exit: $($process.ExitCode)"
    foreach ($log in @('shell.stdout','shell.stderr')) {
        if (Test-Path -LiteralPath (Join-Path $root $log)) { Get-Content -LiteralPath (Join-Path $root $log) }
    }
    if (Test-Path -LiteralPath (Join-Path $root 'result.log')) { Get-Content -Encoding Unicode -LiteralPath (Join-Path $root 'result.log') }
    if (!(Test-Path -LiteralPath (Join-Path $root 'exit.txt')) -or (Get-Content -LiteralPath (Join-Path $root 'exit.txt')) -ne '0') {
        throw 'Non-admin TUN/WFP acceptance failed'
    }
} finally {
    if ($null -ne $process -and !$process.HasExited) { $process.Kill(); $process.WaitForExit(5000) | Out-Null }
    if (Get-Service -Name LitchiTunService -ErrorAction SilentlyContinue) {
        & $exe tun-service uninstall
        if ($LASTEXITCODE -ne 0) { throw 'Fixture service uninstall failed' }
    }
    if (Get-LocalUser -Name $user -ErrorAction SilentlyContinue) { Remove-LocalUser -Name $user }
    # Runner disposal handles the unique test directory.
}
