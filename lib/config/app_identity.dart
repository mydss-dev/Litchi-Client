abstract final class AppIdentity {
  // Console builds set this from the verified public key, never the display name.
  static const brandId = String.fromEnvironment('APP_BRAND_ID');
  static const storageKey = brandId == '' ? 'litchi' : brandId;
  static const storageDirectoryName = brandId == ''
      ? 'Litchi'
      : 'Client_$brandId';
  static const tunInterfaceAlias = brandId == '' ? 'Litchi' : 'Client_$brandId';
  static const instancePing = 'CLIENT_FOCUS_V1:$storageKey';
  static const instancePong = 'CLIENT_FOCUS_OK_V1:$storageKey';
  static final instanceLockPort = brandId.isEmpty
      ? 54891
      : 49152 + int.parse(brandId.substring(1, 9), radix: 16) % 16384;
  static const autoStartValueName = brandId == ''
      ? 'LitchiClient'
      : 'Client_$brandId';

  static String preferenceKey(String key) =>
      brandId.isEmpty ? key : '$brandId.$key';
}
