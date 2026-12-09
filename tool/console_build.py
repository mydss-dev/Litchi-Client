"""Build a verified console request without access to configuration signing seeds."""
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess


def run(*args):
    executable = shutil.which(args[0])
    if not executable:
        raise FileNotFoundError('Required build tool not found: ' + args[0])
    # Dart's hook runner checks the .exe suffix case-sensitively on Windows.
    if os.name == 'nt' and executable.lower().endswith('.exe'):
        executable = executable[:-4] + '.exe'
    subprocess.run([executable, *args[1:]], check=True)


def prepare_dmg_volume_icon(stage: Path) -> None:
    """Build a Finder volume icon from the same processed brand image."""
    source = Path('assets/images/app_icon.png')
    if not source.is_file():
        raise ValueError('Processed brand icon is missing')
    iconset = Path('console-volume.iconset')
    iconset.mkdir()
    for size in (16, 32, 128, 256, 512):
        for scale in (1, 2):
            pixels = str(size * scale)
            suffix = '@2x' if scale == 2 else ''
            run('sips', '-z', pixels, pixels, str(source), '--out',
                str(iconset / f'icon_{size}x{size}{suffix}.png'))
    run('iconutil', '-c', 'icns', str(iconset), '-o', str(stage / '.VolumeIcon.icns'))
    if not (stage / '.VolumeIcon.icns').is_file():
        raise ValueError('DMG volume icon generation failed')
    run('SetFile', '-a', 'C', str(stage))


def replace_identity_text(path: str, old: str, new: str) -> None:
    file = Path(path)
    text = file.read_text(encoding='utf-8')
    if old not in text:
        raise ValueError('Expected identity source is missing: ' + path)
    file.write_text(text.replace(old, new), encoding='utf-8')


def apply_brand_identity(key: str) -> dict:
    """One public key owns one stable brand; never migrate test identities."""
    raw_key = base64.urlsafe_b64decode(key + '=')
    if len(raw_key) != 32:
        raise ValueError('Invalid signing public key length')
    digest = hashlib.sha256(raw_key).hexdigest()
    brand = 'b' + digest[:24]
    app_id = 'com.client.' + brand
    service = 'ClientTun_' + brand
    interface = 'Client_' + brand
    # Keep the Android source namespace: it names internal Kotlin classes, not
    # installation identity. Fully qualify components before applicationId changes.
    manifest = 'android/app/src/main/AndroidManifest.xml'
    for component in ('MainActivity', 'LitchiCoreService', 'LitchiVpnService', 'LitchiQuickTileService'):
        replace_identity_text(manifest, 'android:name=".' + component + '"',
                              'android:name="com.litchi.client.' + component + '"')
    os.environ['ANDROID_APPLICATION_ID'] = app_id
    replace_identity_text('macos/Runner/Configs/AppInfo.xcconfig',
                          'PRODUCT_BUNDLE_IDENTIFIER = com.litchi.litchiClient',
                          'PRODUCT_BUNDLE_IDENTIFIER = ' + app_id)
    replace_identity_text('core/singbox/tun_service_windows.go',
                          '"LitchiTunService"', json.dumps(service))
    replace_identity_text('core/singbox/tun_service_windows.go',
                          '"Litchi TUN Service"', json.dumps(service))
    replace_identity_text('core/singbox/tun_service_windows.go',
                          r'`SOFTWARE\Litchi\TunService`',
                          '`SOFTWARE\\Client\\' + brand + '\\TunService`')
    replace_identity_text('core/singbox/tun_bridge.go', '"Litchi"', json.dumps(interface))
    # WFP sublayers are machine-global too, and must not be shared by brands.
    guid = (f'    0x{digest[:8]},\n    0x{digest[8:12]},\n    0x{digest[12:16]},\n'
            + '    {' + ', '.join('0x' + digest[i:i + 2] for i in range(16, 32, 2)) + '}};')
    replace_identity_text('windows/runner/wfp_kill_switch.cpp',
                          '    0x183ec698,\n    0x78ad,\n    0x4f07,\n'
                          '    {0x8d, 0x57, 0x0e, 0xae, 0xc7, 0xe4, 0x6c, 0x91}};', guid)
    return {'brand': brand, 'app_id': app_id, 'service': service}


def main():
    target = os.environ['CONSOLE_PLATFORM']
    request_id = os.environ['CONSOLE_REQUEST_ID']
    key = os.environ['CONSOLE_PUBLIC_KEY']
    url = os.environ['CONSOLE_CONFIG_URL']
    if target not in ('windows', 'android', 'macos') or not re.fullmatch(r'[0-9a-f-]{36}', request_id):
        raise ValueError('Invalid platform or request ID')
    if not re.fullmatch(r'[A-Za-z0-9_-]{43}', key):
        raise ValueError('Invalid signing public key')
    # The downloader pins public DNS addresses; verifies signature and exact payload.
    run('node', '--input-type=module', '-e', '''
import {readPublicFile,verifyFile} from './build-console/file-check.mjs';
import {writeFile} from 'node:fs/promises';
const text=await readPublicFile(process.env.CONSOLE_CONFIG_URL,AbortSignal.timeout(15000));
verifyFile(text,process.env.CONSOLE_PUBLIC_KEY,process.env.CONSOLE_EXPECTED_PAYLOAD);
await writeFile('console-config.json',text);
''')
    envelope = json.loads(Path('console-config.json').read_text(encoding='utf-8'))
    payload = json.loads(base64.urlsafe_b64decode(envelope['payload_b64'] + '==='))
    name = payload.get('app_name')
    if (not isinstance(name, str) or not re.fullmatch(r'[\w .-]{2,24}', name)
            or name != name.strip() or name.startswith('.') or name.endswith('.') or '..' in name
            or not any(c.isalnum() for c in name)
            or re.fullmatch(r'(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\..*)?', name, re.I)):
        raise ValueError('Invalid application name: use letters, numbers, spaces, dots or hyphens; avoid reserved filenames')
    if payload.get('panel_type') not in ('v2board', 'xiao_v2board', 'xboard'):
        raise ValueError('Invalid panel type')
    if not isinstance(payload.get('config_version'), int) or payload['config_version'] < 1:
        raise ValueError('Invalid configuration version')
    # Use repository version for display, run number for monotonic Android build numbers.
    pubspec = Path('pubspec.yaml').read_text(encoding='utf-8')
    match = re.search(r'^version:\s*(\d+\.\d+\.\d+)', pubspec, re.M)
    if not match:
        raise ValueError('Repository version is missing')
    version = match.group(1)
    build_number = int(os.environ.get('GITHUB_RUN_NUMBER', '1'))
    identity = apply_brand_identity(key)
    run('dart', 'run', 'tool/apply_branding.dart', 'console-config.json', '--public-key=' + key, '--require-logo')
    # Windows path_provider/shared_preferences derive their directory from these
    # resource fields. Keep them stable across display-name changes.
    resource = Path('windows/runner/Runner.rc')
    resource_text = resource.read_text(encoding='utf-8')
    for field, value in [('CompanyName', 'Client'), ('ProductName', identity['app_id'])]:
        resource_text, count = re.subn(r'(VALUE "' + field + r'", )"[^"\n]*"',
                                       lambda m: m.group(1) + json.dumps(value), resource_text)
        if count != 1:
            raise ValueError('Windows identity resource is missing: ' + field)
    resource.write_text(resource_text, encoding='utf-8')
    defines = ['--build-name=' + version, '--build-number=' + str(build_number),
               '--dart-define=APP_BRAND_ID=' + identity['brand'],
               '--dart-define=APP_VERSION=' + version, '--dart-define=CONFIG_URL=' + url,
               '--dart-define=APP_NAME=' + name, '--dart-define=SIGNING_PUBLIC_KEY=' + key]
    output = Path('console-output')
    output.mkdir(exist_ok=True)
    package_name = name + '-' + version
    if target == 'android':
        required = ['ANDROID_KEYSTORE_BASE64', 'ANDROID_KEYSTORE_PASSWORD', 'ANDROID_KEY_ALIAS', 'ANDROID_KEY_PASSWORD']
        if not all(os.environ.get(k) for k in required):
            raise ValueError('Stable Android release signing secrets are required; temporary signing is forbidden')
        Path('android/app/upload-keystore.jks').write_bytes(base64.b64decode(os.environ[required[0]], validate=True))
        def escape(value):
            return value.replace('\\', '\\\\').replace('\n', '\\n').replace('\r', '\\r').replace('=', '\\=').replace(':', '\\:')
        Path('android/key.properties').write_text('storeFile=upload-keystore.jks\n' + '\n'.join(
            field + '=' + escape(os.environ[var]) for field, var in [('storePassword',required[1]),('keyAlias',required[2]),('keyPassword',required[3])]) + '\n', encoding='utf-8')
        run('bash', 'tool/build_libbox_android.sh')
        run('flutter', 'build', 'apk', '--release', *defines)
        import zipfile
        apk = Path('build/app/outputs/flutter-apk/app-release.apk')
        with zipfile.ZipFile(apk) as archive:
            if 'lib/arm64-v8a/libbox.so' not in archive.namelist():
                raise ValueError('APK is missing arm64 core')
        shutil.copy2(apk, output / (package_name + '.apk'))
    elif target == 'windows':
        run('flutter', 'build', 'windows', '--release', *defines)
        release = 'build/windows/x64/runner/Release'
        run('pwsh', '-NoProfile', '-File', 'tool/bundle_windows_singbox.ps1', '-ReleaseDir', release)
        run('pwsh', '-NoProfile', '-File', 'tool/install_inno_chinese.ps1')
        # Native Flutter output stays stable; ship the branded executable name.
        executable_name = name + '.exe'
        if executable_name != 'Client.exe':
            Path(release, 'Client.exe').rename(Path(release, executable_name))
        run('C:/Program Files (x86)/Inno Setup 6/ISCC.exe', '/DMyAppVersion=' + version,
            '/DMyAppId=' + identity['app_id'], '/DMyTunServiceName=' + identity['service'],
            '/DMyInstallDirectory=' + identity['app_id'],
            '/DMyAppName=' + name, '/DMyAppPublisher=' + name, '/DMyAppExeName=' + executable_name,
            '/DMyOutputBaseFilename=' + package_name, 'litchi_setup.iss')
        shutil.copy2(Path('installer_output') / (package_name + '.exe'), output / (package_name + '.exe'))
    else:
        run('flutter', 'build', 'macos', '--release', *defines)
        app = 'build/macos/Build/Products/Release/Client.app'
        run('bash', 'tool/bundle_macos_singbox.sh', app)
        # Changing the hosted runner must never silently ship a single-architecture app.
        import plistlib
        app_path = Path(app)
        info_path = app_path / 'Contents/Info.plist'
        with info_path.open('rb') as info:
            app_info = plistlib.load(info)
        executable = app_info['CFBundleExecutable']
        app_info['CFBundleName'] = name
        app_info['CFBundleDisplayName'] = name
        with info_path.open('wb') as info:
            plistlib.dump(app_info, info)
        for binary in [app_path / 'Contents/MacOS' / executable,
                       app_path / 'Contents/Frameworks/App.framework/App',
                       app_path / 'Contents/Frameworks/FlutterMacOS.framework/FlutterMacOS',
                       app_path / 'Contents/Frameworks/liblitchi_singbox.dylib']:
            run('lipo', str(binary), '-verify_arch', 'x86_64', 'arm64')
        run('codesign', '--force', '--options', 'runtime', '--sign', '-', app + '/Contents/Frameworks/liblitchi_singbox.dylib')
        run('codesign', '--force', '--deep', '--options', 'runtime', '--sign', '-', '--entitlements', 'macos/Runner/Release.entitlements', app)
        run('codesign', '--verify', '--deep', '--strict', app)
        stage = Path('console-dmg-stage')
        stage.mkdir()
        shutil.copytree(app, stage / (name + '.app'), symlinks=True)
        (stage / 'Applications').symlink_to('/Applications')
        prepare_dmg_volume_icon(stage)
        run('hdiutil', 'create', '-volname', name, '-srcfolder', str(stage), '-format', 'UDZO', str(output / (package_name + '.dmg')))
        run('hdiutil', 'verify', str(output / (package_name + '.dmg')))
    packages = []
    for path in output.iterdir():
        if path.is_file():
            packages.append({'filename':path.name, 'size':path.stat().st_size, 'sha256':hashlib.file_digest(path.open('rb'), 'sha256').hexdigest()})
    manifest = {'request_id':request_id, 'platform':target, 'version':version, 'build_number':build_number,
                'application_id':identity['app_id'], 'brand_id':identity['brand'],
                'config_version':payload['config_version'], 'signing_public_key':key,
                'source_commit':os.environ.get('GITHUB_SHA',''), 'packages':packages,
                'signing':'ad-hoc-not-notarized' if target == 'macos' else 'repository-release-key' if target == 'android' else 'unsigned-installer'}
    (output / 'build-manifest.json').write_text(json.dumps(manifest, indent=2), encoding='utf-8')


if __name__ == '__main__':
    main()
