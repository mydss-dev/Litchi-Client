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
    if not isinstance(name, str) or not re.fullmatch(r'[\w\u3400-\u9fff .-]{2,24}', name):
        raise ValueError('Build application name only supports letters, numbers, spaces, dots and hyphens')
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
    run('dart', 'run', 'tool/apply_branding.dart', 'console-config.json', '--public-key=' + key)
    defines = ['--build-name=' + version, '--build-number=' + str(build_number),
               '--dart-define=APP_VERSION=' + version, '--dart-define=CONFIG_URL=' + url,
               '--dart-define=SIGNING_PUBLIC_KEY=' + key]
    output = Path('console-output')
    output.mkdir(exist_ok=True)
    package_name = 'client-' + version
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
        # Keep Client.exe as the generated native output; branding metadata remains customized.
        run('C:/Program Files (x86)/Inno Setup 6/ISCC.exe', '/DMyAppVersion=' + version,
            '/DMyAppName=' + name, '/DMyAppPublisher=' + name, '/DMyAppExeName=Client.exe',
            '/DMyOutputBaseFilename=' + package_name, 'litchi_setup.iss')
        shutil.copy2(Path('installer_output') / (package_name + '.exe'), output / (package_name + '.exe'))
    else:
        run('flutter', 'build', 'macos', '--release', *defines)
        app = 'build/macos/Build/Products/Release/Client.app'
        run('bash', 'tool/bundle_macos_singbox.sh', app)
        # Changing the hosted runner must never silently ship a single-architecture app.
        import plistlib
        app_path = Path(app)
        with (app_path / 'Contents/Info.plist').open('rb') as info:
            executable = plistlib.load(info)['CFBundleExecutable']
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
        shutil.copytree(app, stage / 'Client.app', symlinks=True)
        (stage / 'Applications').symlink_to('/Applications')
        run('hdiutil', 'create', '-volname', name, '-srcfolder', str(stage), '-format', 'UDZO', str(output / (package_name + '.dmg')))
        run('hdiutil', 'verify', str(output / (package_name + '.dmg')))
    packages = []
    for path in output.iterdir():
        if path.is_file():
            packages.append({'filename':path.name, 'size':path.stat().st_size, 'sha256':hashlib.file_digest(path.open('rb'), 'sha256').hexdigest()})
    manifest = {'request_id':request_id, 'platform':target, 'version':version, 'build_number':build_number,
                'config_version':payload['config_version'], 'signing_public_key':key,
                'source_commit':os.environ.get('GITHUB_SHA',''), 'packages':packages,
                'signing':'ad-hoc-not-notarized' if target == 'macos' else 'repository-release-key' if target == 'android' else 'unsigned-installer'}
    (output / 'build-manifest.json').write_text(json.dumps(manifest, indent=2), encoding='utf-8')


if __name__ == '__main__':
    main()
