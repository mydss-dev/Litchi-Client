// Temporary verification for the A1 fix: the compact bar keeps its four
// destinations when the panel turns plans off, and the plans page states why
// instead of showing an empty catalogue.

import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:litchi_client/app/app_controller.dart';
import 'package:litchi_client/config/app_config.dart';
import 'package:litchi_client/config/panel_backend.dart';
import 'package:litchi_client/v3/app/v3_nav.dart';
import 'package:litchi_client/v3/app/v3_shell.dart';
import 'package:litchi_client/v3/pages/v3_shop_page.dart';
import 'package:litchi_client/v3/theme/v3_palette.dart';

import 'visual/v3_visual_fixture.dart';

PanelFeatures get _shopClosed => PanelFeatures.legacy.apply({'shop': false});

void main() {
  setUp(() => AppConfig.panelFeatures = PanelFeatures.legacy);
  tearDown(() => AppConfig.panelFeatures = PanelFeatures.legacy);

  test('nav model keeps the shop tab when the panel disables plans', () {
    AppConfig.panelFeatures = _shopClosed;
    expect(kMobilePrimary.map((i) => i.page), contains(AppPage.shop));
    expect(selectedPrimaryIndex(AppPage.shop), 2);
    // Secondary destinations still collapse onto 我的.
    expect(selectedPrimaryIndex(AppPage.orders), 3);
  });

  testWidgets('compact dock keeps four tabs with plans disabled',
      (tester) async {
    AppConfig.panelFeatures = _shopClosed;
    tester.view.physicalSize = const Size(390, 844);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final controller = VisualV3Controller(AppPage.dashboard);
    addTearDown(controller.disposeVisual);
    await tester.pumpWidget(MaterialApp(
      theme: V3Theme.light(),
      home: AppScope(controller: controller, child: const V3Shell()),
    ));
    await tester.pumpAndSettle();

    for (final page in ['dashboard', 'nodes', 'shop', 'account']) {
      expect(find.byKey(ValueKey('v3-dock-$page')), findsOneWidget,
          reason: '$page tab must survive panelFeatures.shop == false');
    }
    // The tab is a real button, not a painted label: it carries its own
    // gesture handling. (The fixture pins `page` to `visualPage`, so the
    // navigation result itself is asserted on the controller below.)
    expect(
        find.descendant(
            of: find.byKey(const ValueKey('v3-dock-shop')),
            matching: find.byType(GestureDetector)),
        findsWidgets);
    expect(tester.takeException(), isNull);
  });

  test('closed plans stay reachable, closed secondary pages do not', () {
    AppConfig.panelFeatures = PanelFeatures.legacy.apply(
        {'shop': false, 'orders': false});
    final controller = AppController();
    addTearDown(controller.dispose);

    controller.goToPage(AppPage.shop);
    expect(controller.page, AppPage.shop,
        reason: 'the permanent 套餐 tab must not be a dead button');

    // Orders has no permanent entry point while closed, so the shell keeps
    // refusing the call rather than landing the user on a stranded page.
    controller.goToPage(AppPage.orders);
    expect(controller.page, AppPage.shop);
  });

  testWidgets('plans page explains that plans are unavailable',
      (tester) async {
    AppConfig.panelFeatures = _shopClosed;
    tester.view.physicalSize = const Size(390, 844);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final controller = VisualV3Controller(AppPage.shop);
    addTearDown(controller.disposeVisual);
    await tester.pumpWidget(AppScope(
      controller: controller,
      child: MaterialApp(
        theme: V3Theme.light(),
        home: const Scaffold(body: V3ShopPage()),
      ),
    ));
    await tester.pumpAndSettle();

    expect(find.text('套餐暂未开放'), findsOneWidget);
    expect(find.textContaining('联系客服'), findsOneWidget);
    expect(find.text('购买套餐'), findsNothing);
    expect(tester.takeException(), isNull);
  });

  testWidgets('plans page is unchanged when the panel enables plans',
      (tester) async {
    tester.view.physicalSize = const Size(390, 844);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final controller = VisualV3Controller(AppPage.shop);
    addTearDown(controller.disposeVisual);
    await tester.pumpWidget(AppScope(
      controller: controller,
      child: MaterialApp(
        theme: V3Theme.light(),
        home: const Scaffold(body: V3ShopPage()),
      ),
    ));
    await tester.pumpAndSettle();

    expect(find.text('套餐暂未开放'), findsNothing);
    expect(find.text('套餐订阅'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
