import 'package:flutter_test/flutter_test.dart';
import 'package:litchi_client/config/app_config.dart';
import 'package:litchi_client/config/panel_backend.dart';
import 'package:litchi_client/shared/services/api_client.dart';
import 'package:litchi_client/shared/services/panel_api.dart';

// Contract fixtures follow mydss-dev/Xboard b85bea1, not internal DB prices.
class _Client extends ApiClient {
  Map<String, dynamic> response = {'status': 'success', 'data': true};
  final requests =
      <({String method, String path, Map<String, dynamic>? data})>[];

  @override
  Future<Map<String, dynamic>> get(
    String path, {
    Map<String, dynamic>? params,
    bool silent = false,
  }) async {
    requests.add((method: 'GET', path: path, data: params));
    return response;
  }

  @override
  Future<Map<String, dynamic>> post(
    String path, {
    Map<String, dynamic>? data,
    Map<String, dynamic>? headers,
  }) async {
    requests.add((method: 'POST', path: path, data: data));
    return response;
  }
}

void main() {
  late _Client client;
  late PanelApi api;
  setUp(() {
    client = _Client();
    api = PanelApi(client, panelTypeProvider: () => PanelType.xboard);
  });

  test(
    'XBoard defaults enable wallet, gift and bot but not unsupported actions',
    () {
      final oldType = AppConfig.panelType;
      final oldFeatures = AppConfig.panelFeatures;
      addTearDown(() {
        AppConfig.panelType = oldType;
        AppConfig.panelFeatures = oldFeatures;
      });
      AppConfig.applyRemote({
        'panel_type': 'xboard',
        'panel_features': {'wallet': true},
      });
      expect(AppConfig.panelFeatures.wallet, isTrue);
      expect(AppConfig.panelFeatures.giftCard, isTrue);
      expect(AppConfig.panelFeatures.telegram, isTrue);
      expect(AppConfig.canRecharge, isFalse);
      expect(AppConfig.panelType.supportsTelegramUnlink, isFalse);
    },
  );

  test('gift redemption sends XB code field and endpoint', () async {
    await api.redeemGiftCard('  ABCD1234  ');
    expect(client.requests.single.method, 'POST');
    expect(client.requests.single.path, '/user/gift-card/redeem');
    expect(client.requests.single.data, {'code': 'ABCD1234'});
  });

  test('invalid XB code is rejected before request', () async {
    await expectLater(
      api.redeemGiftCard('short'),
      throwsA(isA<ApiException>()),
    );
    expect(client.requests, isEmpty);
  });

  test('Xiao gift request stays compatible', () async {
    final legacy = PanelApi(
      client,
      panelTypeProvider: () => PanelType.xiaoV2board,
    );
    await legacy.redeemGiftCard('short');
    expect(client.requests.single.path, '/user/redeemgiftcard');
    expect(client.requests.single.data, {'giftcard': 'short'});
  });

  test(
    'XB Telegram lookup supports binding; unlink sends no request',
    () async {
      client.response = {
        'status': 'success',
        'data': {'username': '@litchi_bot'},
      };
      expect(await api.getTelegramBotUsername(), 'litchi_bot');
      expect(client.requests.single.path, '/user/telegram/getBotInfo');
      await expectLater(api.unbindTelegram(), throwsA(isA<ApiException>()));
      expect(client.requests, hasLength(1));
    },
  );

  test('unsupported deposit fails before financial request', () async {
    await expectLater(
      api.submitRechargeOrder(1000),
      throwsA(isA<ApiException>()),
    );
    expect(client.requests, isEmpty);
  });

  test('XB failure without code must not report redemption success', () async {
    client.response = {'status': 'fail', 'message': '兑换码已使用', 'data': null};
    await expectLater(
      api.redeemGiftCard('ABCD1234'),
      throwsA(isA<ApiException>()),
    );
  });

  test(
    'resource cents and legacy periods round trip without conversion',
    () async {
      client.response = {
        'status': 'success',
        'data': [
          {
            'id': 8,
            'name': 'Ultra',
            'transfer_enable': 512,
            'month_price': 1280.0,
            'year_price': 11800.0,
            'show': true,
          },
        ],
      };
      final plan = (await api.getPlans()).single;
      expect(plan.monthPrice, 1280);
      expect(plan.yearPrice, 11800);
      client.response = {'status': 'success', 'data': 'XB202612070001'};
      expect(
        await api.submitOrder(planId: plan.id, period: 'month_price'),
        'XB202612070001',
      );
      expect(client.requests.last.data, {
        'plan_id': 8,
        'period': 'month_price',
      });
    },
  );

  test('XB wallet transfer and withdrawal retain cents and routes', () async {
    await api.transferCommission(12880);
    expect(client.requests.last.path, '/user/transfer');
    expect(client.requests.last.data, {'transfer_amount': 12880});
    await api.withdrawCommission(
      amountCents: 10000,
      account: 'test',
      method: 'test',
    );
    expect(client.requests.last.path, '/user/ticket/withdraw');
    expect(client.requests.last.data?['withdraw_amount'], 10000);
  });
}
