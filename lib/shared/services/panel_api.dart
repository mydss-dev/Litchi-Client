import '../../config/app_config.dart';
import '../../config/panel_backend.dart';
import '../models/api_models.dart';
import 'api_client.dart';
import 'secure_logger.dart';
import 'sing_box_config.dart';
import 'subscription_parser.dart';

/// Generic subscription panel API client.
///
/// Handles authentication, user data, subscription parsing, plans, invite and
/// traffic — using the V2Board-compatible REST surface that most panels share.
class PanelApi {
  PanelApi(this._client, {PanelType Function()? panelTypeProvider})
    : _panelTypeProvider = panelTypeProvider ?? _currentPanelType;

  final ApiClient _client;
  final PanelType Function() _panelTypeProvider;

  static PanelType _currentPanelType() => AppConfig.panelType;

  void _requireXiaoV2Board() {
    if (_panelTypeProvider() != PanelType.xiaoV2board) {
      throw const ApiException('当前面板不支持此功能');
    }
  }

  // ── Auth ──────────────────────────────────────────────────────────────────

  Future<AuthResult> login(String email, String password) async {
    final res = await _client.post(
      '/passport/auth/login',
      data: {'email': email, 'password': password},
    );
    _check(res);
    return AuthResult.fromJson(_dataMapOrSelf(res));
  }

  Future<AuthResult> register({
    required String email,
    required String password,
    required String passwordConfirmation,
    String? inviteCode,
    String? emailCode,
  }) async {
    final body = <String, dynamic>{
      'email': email,
      'password': password,
      'password_confirmation': passwordConfirmation,
    };
    if (inviteCode != null && inviteCode.isNotEmpty) {
      body['invite_code'] = inviteCode;
    }
    if (emailCode != null && emailCode.isNotEmpty) {
      body['email_code'] = emailCode;
    }
    final res = await _client.post('/passport/auth/register', data: body);
    _check(res);
    return AuthResult.fromJson(_dataMapOrSelf(res));
  }

  Future<void> changePassword({
    required String oldPassword,
    required String newPassword,
    required String passwordConfirmation,
  }) async {
    final res = await _client.post(
      '/user/changePassword',
      data: {
        'old_password': oldPassword,
        'new_password': newPassword,
        'password_confirmation': passwordConfirmation,
      },
    );
    _check(res);
  }

  // ── Password reset ────────────────────────────────────────────────────────

  /// Sends an email code for registration or password reset.
  /// The registration/reset field alias is selected by PanelBackendAdapter.
  Future<void> sendEmailVerify(
    String email, {
    bool isForgetPassword = false,
  }) async {
    final res = await _client.post(
      '/passport/comm/sendEmailVerify',
      data: {
        'email': email,
        if (isForgetPassword) ...{'isForgetPassword': true, 'isforget': 1},
      },
    );
    _check(res);
    // EZ's supported backend reports data=true on success. A response with
    // code=0 but data=false/null is not proof that an email was sent.
    final sent = res['data'];
    if (sent != true && sent != 1) {
      throw ApiException(extractApiErrorMessage(res) ?? '验证码发送失败，请稍后重试');
    }
  }

  /// Resets the password using the emailed verification code.
  Future<void> updateUserSettings({
    required bool remindExpire,
    required bool remindTraffic,
    required bool autoRenewal,
  }) async {
    final res = await _client.post(
      '/user/update',
      data: {
        'remind_expire': remindExpire ? 1 : 0,
        'remind_traffic': remindTraffic ? 1 : 0,
        'auto_renewal': autoRenewal ? 1 : 0,
      },
    );
    _check(res);
  }

  Future<void> resetPassword({
    required String email,
    required String emailCode,
    required String password,
    required String passwordConfirmation,
  }) async {
    final res = await _client.post(
      '/passport/auth/forget',
      data: {
        'email': email,
        'email_code': emailCode,
        'password': password,
        'password_confirmation': passwordConfirmation,
      },
    );
    _check(res);
  }

  // ── Guest config ─────────────────────────────────────────────────────────

  /// Returns registration config from the panel (email suffixes + verify flag).
  /// Throws on a failed or malformed response so callers retain cached flags.
  Future<RegisterConfig> fetchRegisterConfig() async {
    final res = await _client.get('/guest/comm/config');
    _check(res);
    final data = res['data'];
    if (data is! Map) throw const ApiException('注册配置格式异常');
    final map = Map<String, dynamic>.from(data);
    // Never turn an error page or unrelated object into the default
    // verification-disabled configuration and overwrite known-good cache.
    if (!const [
      'is_email_verify',
      'isEmailVerify',
      'email_verify',
      'emailVerifyRequired',
      'email_whitelist_suffix',
      'emailWhitelistSuffix',
      'email_suffixes',
      'emailSuffixes',
      'stop_register',
      'stopRegister',
      'is_register',
      'isRegister',
      'register_enabled',
      'registerEnabled',
    ].any(map.containsKey)) {
      throw const ApiException('注册配置缺少必要字段');
    }
    return RegisterConfig(
      emailSuffixes: _stringList(
        map['email_whitelist_suffix'] ??
            map['emailWhitelistSuffix'] ??
            map['email_suffixes'] ??
            map['emailSuffixes'],
      ),
      emailVerifyRequired: _truthy(
        map['is_email_verify'] ??
            map['isEmailVerify'] ??
            map['email_verify'] ??
            map['emailVerifyRequired'],
      ),
      registerOpen: _registerOpenFrom(map),
    );
  }

  Future<RegisterConfig> getRegisterConfig() async {
    try {
      return await fetchRegisterConfig();
    } catch (e) {
      if (e is! ApiNotConfiguredException) {
        SecureLogger.debug('get register config failed', e);
      }
      return const RegisterConfig();
    }
  }

  /// Derives "registration open" from the panel's comm config. Different panels
  /// expose this differently: a "closed/stop" flag (truthy ⇒ closed) or an
  /// "open/enabled" flag (truthy ⇒ open). Defaults to open when none present.
  static bool _registerOpenFrom(Map<String, dynamic> map) {
    final closed = map['stop_register'] ?? map['stopRegister'];
    if (closed != null) return !_truthy(closed);
    final open =
        map['is_register'] ??
        map['isRegister'] ??
        map['register_enabled'] ??
        map['registerEnabled'];
    if (open != null) return _truthy(open);
    return true;
  }

  static bool _truthy(Object? value) {
    if (value is bool) return value;
    if (value is num) return value != 0;
    if (value is String) {
      final normalized = value.trim().toLowerCase();
      return normalized == '1' ||
          normalized == 'true' ||
          normalized == 'yes' ||
          normalized == 'on';
    }
    return false;
  }

  static List<String> _stringList(Object? value) {
    if (value is List) {
      return value
          .map((item) => item.toString().trim())
          .where((item) => item.isNotEmpty)
          .toList();
    }
    if (value is String) {
      final text = value.trim();
      if (text.isEmpty) return const [];
      return text
          .split(RegExp(r'[,，\s]+'))
          .map((item) => item.trim())
          .where((item) => item.isNotEmpty)
          .toList();
    }
    return const [];
  }

  // ── User ──────────────────────────────────────────────────────────────────

  Future<List<RemoteLoginLog>> getLoginLogs() async {
    try {
      final res = await _client.get('/user/login/log');
      _check(res);
      return _dataList(res).map(RemoteLoginLog.fromJson).toList();
    } catch (e) {
      if (e is! ApiNotConfiguredException) {
        SecureLogger.debug('get login logs failed', e);
      }
      return [];
    }
  }

  Future<RemoteUser> getUserInfo({bool silent = false}) async {
    final res = await _client.get('/user/info', silent: silent);
    _check(res);
    return RemoteUser.fromJson(_dataMap(res));
  }

  Future<void> redeemGiftCard(String giftCard) async {
    final xboard = _panelTypeProvider() == PanelType.xboard;
    if (!xboard) _requireXiaoV2Board();
    final code = giftCard.trim();
    if (code.isEmpty) throw const ApiException('兑换码不能为空');
    if (xboard && (code.length < 8 || code.length > 32)) {
      throw const ApiException('兑换码应为 8–32 位');
    }
    final res = await _client.post(
      xboard ? '/user/gift-card/redeem' : '/user/redeemgiftcard',
      data: {xboard ? 'code' : 'giftcard': code},
    );
    _check(res);
  }

  Future<String> getTelegramBotUsername() async {
    if (_panelTypeProvider() != PanelType.xboard) _requireXiaoV2Board();
    final res = await _client.get('/user/telegram/getBotInfo');
    _check(res);
    final username = _dataMap(res)['username']?.toString().trim() ?? '';
    if (username.isEmpty) throw const ApiException('Telegram 机器人未配置');
    return username.startsWith('@') ? username.substring(1) : username;
  }

  Future<void> unbindTelegram() async {
    _requireXiaoV2Board();
    final res = await _client.get('/user/unbindTelegram');
    _check(res);
  }

  // ── Subscription / Nodes ─────────────────────────────────────────────────

  Future<String> getSubscribeUrl() async {
    final info = await getSubscribeInfo();
    if (info.subscribeUrl.isNotEmpty) return info.subscribeUrl;
    throw const ApiException('无法获取订阅地址');
  }

  Future<RemoteSubscribe> getSubscribeInfo({bool silent = false}) async {
    final res = await _client.get('/user/getSubscribe', silent: silent);
    _check(res);
    final data = res['data'];
    if (data is Map) {
      return RemoteSubscribe.fromJson(Map<String, dynamic>.from(data));
    }
    throw const ApiException('无法获取订阅信息');
  }

  /// Optional user-visible server metadata. This is NOT a connection profile:
  /// use it only to decorate nodes already present in the user's subscription.
  Future<List<Map<String, dynamic>>> getNodeMetadata() async {
    final res = await _client.get('/user/server/fetch');
    _check(res);
    return _requiredDataList(res);
  }

  /// Fetches [subscribeUrl] and parses the returned node list.
  /// Returns nodes plus optional updated traffic from the subscription-userinfo header.
  Future<SubscriptionResult> fetchSubscription(String subscribeUrl) async {
    final res = await _client.getPlainUrl(
      subscribeUrl,
      headers: {
        // This V2Board backend selects its modern native JSON generator only
        // when the sing-box version is present in the user agent.
        'User-Agent': SingBoxConfig.subscriptionUserAgent,
        'Accept': 'application/json, text/plain;q=0.9, */*;q=0.8',
      },
    );
    final body = (res.data ?? '').trim();

    SecureLogger.warn(
      'fetchSubscription status=${res.statusCode} chars=${body.length} '
      'shape=${_subscriptionShape(body)} url=${_redactUrl(subscribeUrl)}',
    );

    SubTraffic? traffic;
    final userinfo = res.headers.value('subscription-userinfo');
    if (userinfo != null) traffic = SubTraffic.fromHeader(userinfo);

    if (body.isEmpty) return SubscriptionResult(nodes: [], traffic: traffic);

    final profile = SubscriptionParser.parseProfile(body);
    if (profile.nodes.isEmpty) {
      SecureLogger.warn('fetchSubscription parsed 0 nodes from non-empty body');
    }
    return SubscriptionResult(nodes: profile.nodes, traffic: traffic);
  }

  /// Describes a subscription body without leaking node contents into logs.
  static String _subscriptionShape(String body) {
    if (body.isEmpty) return 'empty';
    if (body.startsWith('{')) return 'json-object';
    if (body.startsWith('[')) return 'json-array';
    if (body.startsWith('vmess://')) return 'vmess-uri';
    if (body.startsWith('vless://')) return 'vless-uri';
    if (body.startsWith('trojan://')) return 'trojan-uri';
    if (body.startsWith('ss://')) return 'ss-uri';
    return 'unrecognized';
  }

  /// Returns the subscription URL with only the scheme and host, safe to log.
  ///
  /// The entire subscription URL is treated as a secret: tokens commonly live
  /// in the path (e.g. `/link/<token>`) as well as the query string, and the
  /// URL itself is sufficient to download all node credentials.
  static String _redactUrl(String url) {
    final uri = Uri.tryParse(url);
    if (uri == null) return '<invalid-url>';
    return '${uri.scheme}://${uri.host}/<redacted>';
  }

  // ── Plans ─────────────────────────────────────────────────────────────────

  Future<List<RemotePlan>> getPlans() async {
    final res = await _client.get('/user/plan/fetch');
    _check(res);
    return _requiredDataList(res).map(RemotePlan.fromJson).toList();
  }

  // ── Invite ────────────────────────────────────────────────────────────────

  Future<RemoteInvite> getInviteInfo() async {
    final res = await _client.get('/user/invite/fetch');
    _check(res);
    final data = res['data'];
    if (data is Map<String, dynamic>) return RemoteInvite.fromJson(data);
    if (data is Map) {
      return RemoteInvite.fromJson(Map<String, dynamic>.from(data));
    }
    if (data is List) return RemoteInvite.fromJson({'codes': data});
    throw const ApiException('服务器返回数据格式异常');
  }

  Future<void> createInviteCode() async {
    final res = await _client.get('/user/invite/save');
    _check(res);
  }

  Future<List<RemoteInviteRecord>> getInviteDetails({
    int current = 1,
    int pageSize = 10,
  }) async {
    final res = await _client.get(
      '/user/invite/details',
      params: {'current': current, 'page_size': pageSize},
    );
    _check(res);
    return _dataList(res).map(RemoteInviteRecord.fromJson).toList();
  }

  Future<RemoteCommConfig> getCommConfig() async {
    final res = await _client.get('/user/comm/config');
    _check(res);
    return RemoteCommConfig.fromJson(_dataMap(res));
  }

  Future<void> transferCommission(int amountCents) async {
    final res = await _client.post(
      '/user/transfer',
      data: {'transfer_amount': amountCents},
      headers: {'Idempotency-Key': _idempotencyKey('transfer-commission')},
    );
    _check(res);
  }

  Future<void> withdrawCommission({
    required int amountCents,
    required String account,
    required String method,
  }) async {
    final res = await _client.post(
      '/user/ticket/withdraw',
      data: {
        'withdraw_amount': amountCents,
        'withdraw_account': account,
        'withdraw_method': method,
      },
      headers: {'Idempotency-Key': _idempotencyKey('withdraw-commission')},
    );
    _check(res);
  }

  // ── Traffic ───────────────────────────────────────────────────────────────

  Future<List<RemoteTrafficLog>> getTrafficLog() async {
    final res = await _client.get('/user/stat/getTrafficLog');
    _check(res);
    return _requiredDataList(res).map(RemoteTrafficLog.fromJson).toList();
  }

  // ── Idempotency helper ────────────────────────────────────────────────────

  /// Generates a client-side idempotency key for financial POST requests.
  ///
  /// The key is sent as an `Idempotency-Key` header.  A server that recognises
  /// the header can de-duplicate retried submissions.  Even without server
  /// support the header is harmless — real double-submit prevention also
  /// depends on the server-side unique constraint on trade_no / order id.
  static String _idempotencyKey(String action) {
    final ts = DateTime.now().microsecondsSinceEpoch;
    final rand = (DateTime.now().hashCode ^ ts) & 0x7FFFFFFF;
    return 'litchi-$action-$ts-${rand.toRadixString(36)}';
  }

  // ── Order ─────────────────────────────────────────────────────────────────

  Future<String> getCommCurrencySymbol() async {
    try {
      final res = await _client.get('/user/comm/config');
      _check(res);
      return (res['data'] as Map?)?['currency_symbol']?.toString() ?? '¥';
    } catch (e) {
      // No server configured yet (setup state or the review bypass) is normal,
      // not a failure worth a log line.
      if (e is! ApiNotConfiguredException) {
        SecureLogger.debug('get currency symbol failed', e);
      }
      return '¥';
    }
  }

  Future<CouponResult?> verifyCoupon(String code, int planId) async {
    final res = await _client.post(
      '/user/coupon/check',
      data: {'code': code, 'plan_id': planId},
    );
    _check(res);
    if (res['data'] == null) return null;
    return CouponResult.fromJson(_dataMap(res));
  }

  Future<String> submitOrder({
    required int planId,
    required String period,
    String? couponCode,
  }) async {
    final data = <String, dynamic>{'plan_id': planId, 'period': period};
    if (couponCode != null && couponCode.isNotEmpty) {
      data['coupon_code'] = couponCode;
    }
    final res = await _client.post(
      '/user/order/save',
      data: data,
      headers: {'Idempotency-Key': _idempotencyKey('submit-order')},
    );
    _check(res);
    return res['data']?.toString() ?? '';
  }

  /// Creates a wallet top-up order. [amountCents] is the amount in cents (fen).
  /// Returns the trade_no for the subsequent checkout call.
  Future<String> submitRechargeOrder(int amountCents) async {
    if (!_panelTypeProvider().supportsRecharge) {
      throw const ApiException('当前面板不支持余额充值');
    }
    final res = await _client.post(
      '/user/order/save',
      data: {'period': 'deposit', 'deposit_amount': amountCents, 'plan_id': 0},
      headers: {'Idempotency-Key': _idempotencyKey('recharge-order')},
    );
    _check(res);
    return res['data']?.toString() ?? '';
  }

  Future<List<RemotePaymentMethod>> getPaymentMethods() async {
    final res = await _client.get('/user/order/getPaymentMethod');
    _check(res);
    return _dataList(res).map(RemotePaymentMethod.fromJson).toList();
  }

  Future<RemoteOrderPaymentDetail> getOrderPaymentDetail(String tradeNo) async {
    final res = await _client.get(
      '/user/order/detail',
      params: {'trade_no': tradeNo},
    );
    _check(res);
    return RemoteOrderPaymentDetail.fromJson(_dataMap(res));
  }

  /// Returns checkout result with URL and type.
  /// type=0: QR code content — encode as QR.
  /// type=1: Redirect URL — open in browser.
  /// Empty URL means no external payment page was created; verify the order
  /// status before treating checkout as complete.
  Future<CheckoutResult> checkoutOrder(String tradeNo, int? methodId) async {
    final data = <String, dynamic>{'trade_no': tradeNo};
    if (methodId != null) data['method'] = methodId;
    final res = await _client.post(
      '/user/order/checkout',
      data: data,
      headers: {'Idempotency-Key': _idempotencyKey('checkout-order')},
    );
    _check(res);
    final url = res['data']?.toString() ?? '';
    final type = (res['type'] as num?)?.toInt() ?? 0;
    return CheckoutResult(url, type);
  }

  Future<List<RemoteOrder>> fetchOrders() async {
    final res = await _client.get('/user/order/fetch');
    _check(res);
    return _dataList(res).map(RemoteOrder.fromJson).toList();
  }

  Future<void> cancelOrder(String tradeNo) async {
    final res = await _client.post(
      '/user/order/cancel',
      data: {'trade_no': tradeNo},
    );
    _check(res);
  }

  /// Status: 0=pending, 1=processing, 2=cancelled, 3=complete, 4=discounted.
  Future<int> checkOrderStatus(String tradeNo) async {
    final res = await _client.get(
      '/user/order/check',
      params: {'trade_no': tradeNo},
    );
    _check(res);
    return (res['data'] as num?)?.toInt() ?? 0;
  }

  // ── Notices ───────────────────────────────────────────────────────────────

  /// Returns all announcements. Never throws — returns empty list on failure.
  Future<List<NoticeModel>> getNotices() async {
    try {
      final res = await _client.get('/user/notice/fetch');
      _check(res);
      final list = res['data'] as List? ?? [];
      return list
          .whereType<Map<String, dynamic>>()
          .map(NoticeModel.fromJson)
          .toList();
    } catch (e) {
      if (e is! ApiNotConfiguredException) {
        SecureLogger.debug('get notices failed', e);
      }
      return [];
    }
  }

  // ── Tickets ───────────────────────────────────────────────────────────────

  Future<List<TicketModel>> getTickets() async {
    final res = await _client.get('/user/ticket/fetch');
    _check(res);
    final list = res['data'] as List? ?? [];
    return list
        .whereType<Map<String, dynamic>>()
        .map(TicketModel.fromJson)
        .toList();
  }

  Future<TicketModel> getTicketDetail(int ticketId) async {
    final res = await _client.get(
      '/user/ticket/fetch',
      params: {'id': ticketId},
    );
    _check(res);
    final data = res['data'];
    if (data is Map<String, dynamic>) return TicketModel.fromJson(data);
    throw const ApiException('无法获取工单详情');
  }

  Future<void> createTicket({
    required String subject,
    required int level,
    required String message,
  }) async {
    final res = await _client.post(
      '/user/ticket/save',
      data: {'subject': subject, 'level': level, 'message': message},
    );
    _check(res);
  }

  Future<void> replyTicket({
    required int ticketId,
    required String message,
  }) async {
    final res = await _client.post(
      '/user/ticket/reply',
      data: {'id': ticketId, 'message': message},
    );
    _check(res);
  }

  Future<void> closeTicket(int ticketId) async {
    final res = await _client.post(
      '/user/ticket/close',
      data: {'id': ticketId},
    );
    _check(res);
  }

  void _check(Map<String, dynamic> res) {
    final code = res['code'];
    if ((code != 0 && code != null) || res['status'] == 'fail' ||
        res['status'] == false) {
      throw ApiException(extractApiErrorMessage(res) ?? '请求失败');
    }
  }

  /// Safely extracts `data` as an object. Throws a readable [ApiException]
  /// instead of a raw cast crash when the backend shape changes.
  static Map<String, dynamic> _dataMap(Map<String, dynamic> res) {
    final data = res['data'];
    if (data is Map<String, dynamic>) return data;
    if (data is Map) return Map<String, dynamic>.from(data);
    throw const ApiException('服务器返回数据格式异常');
  }

  static Map<String, dynamic> _dataMapOrSelf(Map<String, dynamic> res) {
    final data = res['data'];
    if (data is Map<String, dynamic>) return data;
    if (data is Map) return Map<String, dynamic>.from(data);
    if (res.containsKey('auth_data') || res.containsKey('token')) return res;
    throw const ApiException('服务器返回数据格式异常');
  }

  /// Safely extracts `data` as a list of objects, skipping malformed items.
  static List<Map<String, dynamic>> _dataList(Map<String, dynamic> res) {
    final data = res['data'];
    if (data is! List) return const [];
    return data
        .map(
          (e) => e is Map<String, dynamic>
              ? e
              : (e is Map ? Map<String, dynamic>.from(e) : null),
        )
        .whereType<Map<String, dynamic>>()
        .toList();
  }

  /// Catalog and history must distinguish a valid empty list from a malformed
  /// response, otherwise malformed API data can erase the user's cached view.
  static List<Map<String, dynamic>> _requiredDataList(
    Map<String, dynamic> res,
  ) {
    final data = res['data'];
    if (data is! List || data.any((item) => item is! Map)) {
      throw const ApiException('服务器返回数据格式异常');
    }
    return data.map((item) => Map<String, dynamic>.from(item as Map)).toList();
  }
}
