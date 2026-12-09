"""Upload a self-hosted Litchi release directory to Cloudflare R2."""

from __future__ import annotations

import mimetypes
import os
from pathlib import Path
import re
import sys
import urllib.parse
from urllib.parse import quote

import boto3
from botocore.config import Config

# Manifests that live at the bucket root: the client derives the update-manifest
# URL as the sibling of CONFIG_URL (which points at config.json).
# config.json is signed by the remote-config key; update.json is signed by the
# independent update-manifest key.
ROOT_MANIFESTS = {"config.json", "update.json"}

# Keep this many release versions' installers in R2. Older ones are deleted
# after each upload so the bucket doesn't grow without bound.
KEEP_RELEASES = 3


def required_env(name: str) -> str:
    value = os.environ.get(name, "").strip()
    if not value:
        raise RuntimeError(f"Missing {name}")
    return value


def cleanup_old_releases(client, bucket: str, keep: int = KEEP_RELEASES) -> None:
    """Delete package objects older than the newest `keep` versions.

    R2 has a finite quota; without this, every tagged release leaves its
    installers behind forever. The newest `keep` versions are retained so a
    client mid-upgrade can still finish downloading an older-but-recent package.
    """
    paginator = client.get_paginator("list_objects_v2")
    versioned = []  # (version_tuple, key)
    for page in paginator.paginate(Bucket=bucket):
        for obj in page.get("Contents", []):
            key = obj["Key"]
            name = key.rsplit("/", 1)[-1]
            if name in ROOT_MANIFESTS:
                continue
            match = re.search(r"(\d+)\.(\d+)\.(\d+)", name)
            if not match:
                continue
            version = tuple(int(part) for part in match.groups())
            versioned.append((version, key))

    if not versioned:
        return

    versions = sorted({version for version, _ in versioned}, reverse=True)
    keep_versions = set(versions[:keep])

    removed = 0
    for version, key in versioned:
        if version not in keep_versions:
            client.delete_object(Bucket=bucket, Key=key)
            removed += 1
            print(
                f"Deleted old release ({'.'.join(map(str, version))}): {key}"
            )
    if removed:
        print(
            f"Cleaned up {removed} old package(s); "
            f"keeping the newest {len(keep_versions)} version(s)."
        )


def upload_console() -> None:
    """Publish isolated console packages; never overwrite config or prune releases."""
    import hashlib
    import json
    from datetime import timedelta, timezone

    root = Path('console-output')
    manifest = json.loads((root / 'build-manifest.json').read_text(encoding='utf-8'))
    request_id = os.environ['CONSOLE_REQUEST_ID']
    platform = os.environ['CONSOLE_PLATFORM']
    if not re.fullmatch(r'[0-9a-f-]{36}', request_id) or platform not in ('windows', 'android', 'macos'):
        raise ValueError('Invalid console upload identity')
    base = required_env('R2_PUBLIC_BASE_URL').rstrip('/')
    if not re.fullmatch(r'https://[a-z0-9-]+\.r2\.dev', base):
        raise ValueError('R2_PUBLIC_BASE_URL must be the public HTTPS r2.dev origin')
    if manifest['request_id'] != request_id or manifest['platform'] != platform:
        raise ValueError('Manifest identity mismatch')
    client = boto3.client('s3', endpoint_url=f"https://{required_env('R2_ACCOUNT_ID')}.r2.cloudflarestorage.com",
                          aws_access_key_id=required_env('R2_ACCESS_KEY_ID'),
                          aws_secret_access_key=required_env('R2_SECRET_ACCESS_KEY'), region_name='auto',
                          config=Config(signature_version='s3v4', retries={'max_attempts': 4}))
    bucket = required_env('R2_BUCKET')
    prefix = f'console-temp/{request_id}/{platform}/'
    packages = manifest['packages']
    if not packages:
        raise ValueError('No packages to upload')
    for package in packages:
        name = package['filename']
        if not isinstance(name, str) or len(name) > 160 or not re.fullmatch(r'[\w .-]+\.(exe|apk|dmg)', name) or name.startswith(('.', ' ')) or '..' in name:
            raise ValueError('Invalid package filename')
        path = root / name
        with path.open('rb') as handle:
            digest = hashlib.file_digest(handle, 'sha256').hexdigest()
        if path.stat().st_size != package['size'] or digest != package['sha256']:
            raise ValueError('Package integrity mismatch')
        client.upload_file(str(path), bucket, prefix + name, ExtraArgs={
            'ContentType': 'application/octet-stream', 'CacheControl': 'no-store',
            'ContentDisposition': f"attachment; filename=\"client{Path(name).suffix}\"; filename*=UTF-8''{quote(name, safe='')}", 'Metadata': {'sha256': digest}})
        head = client.head_object(Bucket=bucket, Key=prefix + name)
        if head['ContentLength'] != package['size'] or head.get('Metadata', {}).get('sha256') != digest:
            raise ValueError('Uploaded package verification failed')
        package['uploaded_at'] = head['LastModified'].astimezone(timezone.utc).isoformat()
        package['expires_at'] = (head['LastModified'] + timedelta(days=3)).astimezone(timezone.utc).isoformat()
        package['url'] = base + '/' + prefix + quote(name)
    manifest['retention_days'] = 3
    # Publish readiness last: readers must never see links to incomplete uploads.
    client.put_object(Bucket=bucket, Key=prefix + 'build-manifest.json',
                      Body=json.dumps(manifest).encode('utf-8'), ContentType='application/json',
                      CacheControl='no-store')
    print(f'Console packages uploaded: {platform}')


def main() -> None:
    if sys.argv[1:] == ['--console']:
        upload_console()
        return
    files = [Path(value) for value in sys.argv[1:]]
    if not files:
        raise RuntimeError(
            "Provide config.json/update.json and at least one package file"
        )
    if any(not path.is_file() for path in files):
        raise RuntimeError("Every upload argument must be a file")
    manifests = [path.name for path in files if path.name in ROOT_MANIFESTS]
    if not manifests or len(files) < 2:
        raise RuntimeError(
            "Upload must contain config.json/update.json and at least one package"
        )

    account_id = required_env("R2_ACCOUNT_ID")
    access_key = required_env("R2_ACCESS_KEY_ID")
    secret_key = required_env("R2_SECRET_ACCESS_KEY")
    bucket = required_env("R2_BUCKET")
    base_url = required_env("DOWNLOAD_BASE_URL").rstrip("/")
    parsed = urllib.parse.urlparse(base_url)

    # The R2 object prefix is the path of DOWNLOAD_BASE_URL: a package uploaded
    # to key "<prefix>/<name>" is served at "<DOWNLOAD_BASE_URL>/<name>", which
    # is exactly the download URL publish_release.ps1 writes into the manifest.
    # There is deliberately no R2_PREFIX fallback — a prefix that disagreed with
    # the download URL would make every installer 404.
    prefix = parsed.path.strip("/")

    client = boto3.client(
        "s3",
        endpoint_url=f"https://{account_id}.r2.cloudflarestorage.com",
        aws_access_key_id=access_key,
        aws_secret_access_key=secret_key,
        region_name="auto",
        config=Config(signature_version="s3v4"),
    )

    for path in files:
        # Manifests always go to the bucket root, because the client derives
        # their URL as the sibling of CONFIG_URL
        # (configUrl.resolve(name)). Package files go under the prefix.
        if path.name in ROOT_MANIFESTS:
            object_key = path.name
        else:
            object_key = f"{prefix}/{path.name}" if prefix else path.name
        content_type = mimetypes.guess_type(path.name)[0] or "application/octet-stream"
        extra = {"ContentType": content_type}
        if path.name in ROOT_MANIFESTS:
            # Short TTL so new releases are visible quickly.
            extra["CacheControl"] = "no-cache, max-age=300"
        else:
            extra["CacheControl"] = "public, max-age=86400"
            extra["ContentDisposition"] = (
                f"attachment; filename*=UTF-8''{quote(path.name)}"
            )
        client.upload_file(str(path), bucket, object_key, ExtraArgs=extra)
        # Print the URL a client actually downloads from. Packages are served at
        # "<DOWNLOAD_BASE_URL>/<name>"; manifests sit at the bucket root.
        if path.name in ROOT_MANIFESTS:
            display_url = f"{parsed.scheme}://{parsed.netloc}/{path.name}"
        else:
            display_url = f"{base_url}/{quote(path.name)}"
        print(f"Uploaded {path.name}: {display_url}")

    cleanup_old_releases(client, bucket)


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        print(f"R2 upload failed: {error}", file=sys.stderr)
        raise
