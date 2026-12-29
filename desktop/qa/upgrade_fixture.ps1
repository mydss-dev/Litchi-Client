# Both packages are produced on the same disposable runner with no production config.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Disposable CI only' }
$old = @(Get-ChildItem 'desktop/qa/base-installer' -Filter '*.exe')
$new = @(Get-ChildItem 'desktop/src-tauri/target/release/bundle/nsis' -Filter '*0.1.1*.exe')
if ($old.Count -ne 1 -or $new.Count -ne 1) { throw 'Both exact QA installers required' }
$dir = Join-Path $env:ProgramFiles 'Litchi Preview'
$app = Join-Path $dir 'litchi-desktop-preview.exe'
$core = Join-Path $dir 'litchi-core.exe'
$uninstall = Join-Path $dir 'uninstall.exe'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$name = 'LitchiPreview'
$launch = ('"{0}" --silent' -f $app)
if ((Test-Path $dir) -or (Get-Service LitchiTunService -ErrorAction SilentlyContinue)) { throw 'Existing install/service' }
$rk = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\Microsoft\Windows\CurrentVersion\Run')
if ($rk) {
    try { if ($null -ne $rk.GetValue($name,$null)) { throw 'Existing preview startup' } }
    finally { $rk.Dispose() }
}
function Invoke-NSIS($file) {
    $proc = Start-Process -FilePath $file -ArgumentList '/S' -PassThru -Wait
    if ($proc.ExitCode -ne 0) { throw "NSIS failed: $($proc.ExitCode)" }
}
# Verify the precisely embedded payload, not the adjacent build-tree exe,
# whose PE metadata may have changed during bundling. For each actual package
# independently extract its executable using the runner's 7-Zip.
$seven = Join-Path $env:ProgramFiles '7-Zip\7z.exe'
if (!(Test-Path $seven)) { throw '7-Zip required for exact payload verification' }
function Package-AppHash($package, $label) {
    $out = Join-Path $env:RUNNER_TEMP "litchi-nsis-$label"
    if (Test-Path $out) { throw 'Existing payload fixture' }
    try {
        & $seven x -y "-o$out" $package | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'NSIS payload extraction failed' }
        $apps = @(Get-ChildItem -LiteralPath $out -Recurse -Filter 'litchi-desktop-preview.exe')
        if ($apps.Count -ne 1) { throw "Expected exactly one embedded app, got $($apps.Count)" }
        return (Get-FileHash -LiteralPath $apps[0].FullName).Hash
    } finally { if (Test-Path $out) { Remove-Item -LiteralPath $out -Recurse -Force } }
}
$oldHash = Package-AppHash $old[0].FullName 'old'
$expected = Package-AppHash $new[0].FullName 'new'
if ($oldHash -eq $expected) { throw 'Distinct actual packaged upgraded binary required' }
$state = Join-Path $env:LOCALAPPDATA 'com.litchi.client.preview'
$marker = Join-Path $state 'qa-upgrade-state.txt'
if (Test-Path $marker) { throw 'Existing fixture marker' }
try {
    Invoke-NSIS $old[0].FullName
    $before = (Get-FileHash -LiteralPath $app).Hash
    if ($before -ne $oldHash) { throw "Original install hash mismatch: actual=$before expected=$oldHash" }
    Write-Host "Old embedded app SHA256: $oldHash; new embedded app SHA256: $expected"
    if (!(Test-Path $key)) { New-Item $key -Force | Out-Null }
    New-ItemProperty -Path $key -Name $name -PropertyType String -Value $launch -Force | Out-Null
    New-Item -ItemType Directory -Path $state -Force | Out-Null
    Set-Content -LiteralPath $marker -Value 'fixture-retained-v1' -NoNewline
    & $core tun-service install --auth-hash ('a'*64) --port 49123
    if ($LASTEXITCODE -ne 0) { throw 'Initial installed service failed' }
    $env:LITCHI_QA_UPGRADE_INSTALLER = $new[0].FullName
    Push-Location desktop/native
    try { cargo test --locked --lib actual_signed_nsis_upgrade -- --ignored --nocapture --test-threads=1; if ($LASTEXITCODE -ne 0) { throw 'Verified upgrade acceptance failed' } }
    finally { Pop-Location }
    $actual = (Get-FileHash -LiteralPath $app).Hash
    if ($actual -ne $expected) { throw "Upgrade did not install the exact new binary: actual=$actual expected=$expected old=$oldHash" }
    if ((Get-ItemPropertyValue -Path $key -Name $name) -ne $launch) { throw 'Upgrade changed the owned startup entry' }
    if ((Get-Content -LiteralPath $marker -Raw) -ne 'fixture-retained-v1') { throw 'Upgrade lost existing application state' }
    if (Get-Service LitchiTunService -ErrorAction SilentlyContinue) { throw 'Upgrade left an obsolete TUN service' }
    & $core version
    if ($LASTEXITCODE -ne 0) { throw 'Upgraded core failed' }
    # Verify the upgraded service can be registered again, then uninstall.
    & $core tun-service install --auth-hash ('b'*64) --port 49124
    if ($LASTEXITCODE -ne 0) { throw 'Upgraded TUN service failed' }
    Invoke-NSIS $uninstall
    if ((Get-Service LitchiTunService -ErrorAction SilentlyContinue) -or (Test-Path $app) -or (Test-Path $core) -or (Test-Path $uninstall)) { throw 'Upgraded installer did not uninstall cleanly' }
    $rk = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\Microsoft\Windows\CurrentVersion\Run')
    if ($rk) { try { if ($null -ne $rk.GetValue($name,$null)) { throw 'Upgraded startup remained' } } finally { $rk.Dispose() } }
    Write-Host 'Actual two-version, signed HTTPS download and NSIS update with retained user state/startup, service reinstallation and uninstall passed.'
} finally {
    Remove-Item Env:\LITCHI_QA_UPGRADE_INSTALLER -ErrorAction SilentlyContinue
    if (Test-Path $uninstall) { Invoke-NSIS $uninstall }
    if (Test-Path $marker) { Remove-Item -LiteralPath $marker -Force }
}
