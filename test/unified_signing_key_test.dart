import 'package:flutter_test/flutter_test.dart';
import 'package:litchi_client/config/remote_config.dart';
import 'package:litchi_client/shared/services/update_manifest_verifier.dart';

void main() {
  test('unified signing parameter controls both verification paths', () {
    const unified = String.fromEnvironment('SIGNING_PUBLIC_KEY');
    expect(RemoteConfigService.publicKeyBase64Url, unified);
    expect(UpdateManifestVerifier.publicKeyBase64Url, unified);
    expect(UpdateManifestVerifier.isConfigured, unified.isNotEmpty);
  });

  test('unified previous key is shared during rotation', () {
    const previous = String.fromEnvironment('SIGNING_PREVIOUS_PUBLIC_KEY');
    if (previous.isNotEmpty) {
      expect(RemoteConfigService.previousPublicKeyBase64Url, previous);
      expect(UpdateManifestVerifier.previousPublicKeyBase64Url, previous);
    }
  });
}
