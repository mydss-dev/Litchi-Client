import 'dart:math' as math;

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:litchi_client/app/app_controller.dart';
import 'package:litchi_client/app/core_controller.dart';
import 'package:litchi_client/l10n/generated/app_localizations.dart';
import 'package:litchi_client/v3/app/v3_nav.dart';
import 'package:litchi_client/v3/app/v3_shell.dart';
import 'package:litchi_client/v3/pages/v3_dashboard_page.dart';
import 'package:litchi_client/v3/pages/v3_nodes_page.dart';
import 'package:litchi_client/v3/theme/v3_palette.dart';
import 'package:litchi_client/v3/ui/v3_bottom_dock.dart';
import 'package:litchi_client/v3/ui/v3_glass_surface.dart';
import 'package:litchi_client/v3/ui/v3_layout.dart';
import 'package:material_ui/material_ui.dart';

import 'v3_visual_fixture.dart';

class _Controller extends VisualV3Controller {
  _Controller() : super(AppPage.dashboard);
  AppPage current = AppPage.dashboard;
  ConnectionStatus status = ConnectionStatus.connected;

  @override
  AppPage get page => current;

  @override
  ConnectionStatus get connectionStatus => status;

  @override
  void goToPage(AppPage page) {
    current = page;
    notifyListeners();
  }

  void setStatus(ConnectionStatus next) {
    status = next;
    notifyListeners();
  }
}

Future<void> _pump(
  WidgetTester tester,
  _Controller controller, {
  TargetPlatform platform = TargetPlatform.android,
  Widget? home,
  ThemeMode mode = ThemeMode.light,
  Locale locale = const Locale('zh'),
  ValueNotifier<MediaQueryData>? media,
}) async {
  debugDefaultTargetPlatformOverride = platform;
  tester.view.devicePixelRatio = 1;
  tester.view.physicalSize = platform == TargetPlatform.windows
      ? const Size(900, 700)
      : const Size(320, 800);
  addTearDown(() {
    controller.disposeVisual();
    debugDefaultTargetPlatformOverride = null;
    tester.view.reset();
  });
  await tester.pumpWidget(
    AppScope(
      controller: controller,
      child: MaterialApp(
        locale: locale,
        localizationsDelegates: const [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        theme: V3Theme.light(),
        darkTheme: V3Theme.dark(),
        themeMode: mode,
        builder: media == null
            ? null
            : (context, child) => ValueListenableBuilder(
                valueListenable: media,
                builder: (context, data, _) =>
                    MediaQuery(data: data, child: child!),
              ),
        home: home ?? const V3Shell(),
      ),
    ),
  );
  await tester.pump();
}

double _contrast(Color a, Color b) =>
    (math.max(a.computeLuminance(), b.computeLuminance()) + .05) /
    (math.min(a.computeLuminance(), b.computeLuminance()) + .05);

void main() {
  for (final page in [
    AppPage.dashboard,
    AppPage.nodes,
    AppPage.shop,
    AppPage.account,
  ]) {
    testWidgets('compact primary page supports 200 percent text $page', (
      tester,
    ) async {
      final c = _Controller()..current = page;
      final media = ValueNotifier(
        const MediaQueryData(
          size: Size(320, 800),
          textScaler: TextScaler.linear(2),
          padding: EdgeInsets.only(bottom: 24),
          viewPadding: EdgeInsets.only(bottom: 24),
        ),
      );
      addTearDown(media.dispose);
      await _pump(tester, c, media: media);
      await tester.pumpAndSettle();
      expect(find.byType(V3BottomDock), findsOneWidget);
      expect(tester.takeException(), isNull);
    });
  }

  for (final mode in ThemeMode.values.where((m) => m != ThemeMode.system)) {
    testWidgets(
      'phone action is readable across both connection gradients $mode',
      (tester) async {
        final c = _Controller();
        await _pump(
          tester,
          c,
          mode: mode,
          home: const Scaffold(body: V3DashboardPage()),
        );
        for (final state in [
          ConnectionStatus.connected,
          ConnectionStatus.disconnected,
        ]) {
          c.setStatus(state);
          await tester.pumpAndSettle();
          final text = tester.widget<Text>(
            find.text(state == ConnectionStatus.connected ? '断开连接' : '立即连接'),
          );
          final box = tester.widget<AnimatedContainer>(
            find
                .ancestor(
                  of: find.byKey(const ValueKey('v3-mobile-connect-pill')),
                  matching: find.byType(AnimatedContainer),
                )
                .first,
          );
          final colors = (box.decoration! as BoxDecoration).gradient!.colors;
          for (final fill in [
            ...colors,
            Color.lerp(colors.first, colors.last, .5)!,
          ]) {
            expect(
              _contrast(text.style!.color!, fill),
              greaterThanOrEqualTo(4.5),
            );
          }
        }
        expect(tester.takeException(), isNull);
      },
    );
  }

  for (final locale in [const Locale('zh'), const Locale('en')]) {
    for (final scale in [1.0, 2.0, 2.5]) {
      testWidgets('dock keeps full text scaling $locale $scale', (
        tester,
      ) async {
        final c = _Controller();
        final media = ValueNotifier(
          MediaQueryData(
            size: const Size(320, 800),
            textScaler: TextScaler.linear(scale),
            padding: const EdgeInsets.only(bottom: 24),
            viewPadding: const EdgeInsets.only(bottom: 24),
          ),
        );
        addTearDown(media.dispose);
        await _pump(
          tester,
          c,
          locale: locale,
          media: media,
          home: Scaffold(
            bottomNavigationBar: V3BottomDock(
              controller: c,
              items: kMobilePrimary,
            ),
          ),
        );
        final dock = find.byType(V3BottomDock);
        final labels = find.descendant(of: dock, matching: find.byType(Text));
        expect(labels, findsNWidgets(4));
        for (final label in labels.evaluate()) {
          expect(
            MediaQuery.textScalerOf(label).scale(11),
            closeTo(11 * scale, .01),
          );
          expect(
            tester.getRect(find.byWidget(label.widget)).bottom,
            lessThanOrEqualTo(776),
          );
        }
        if (scale > 1) expect(tester.getSize(dock).height, greaterThan(82));
        await tester.tap(find.byKey(const ValueKey('v3-dock-nodes')));
        expect(c.page, AppPage.nodes);
        expect(tester.takeException(), isNull);
      });
    }
  }

  testWidgets(
    'an interrupted first visit restores immediately with its draft',
    (tester) async {
      final c = _Controller();
      await _pump(tester, c);
      await tester.pumpAndSettle();
      c.goToPage(AppPage.nodes);
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 50));
      final field = find.descendant(
        of: find.byType(V3NodesPage),
        matching: find.byType(TextField),
      );
      await tester.enterText(field, 'Tokyo');
      c.goToPage(AppPage.shop);
      await tester.pump();
      c.goToPage(AppPage.nodes);
      await tester.pump();
      expect(tester.widget<TextField>(field).controller!.text, 'Tokyo');
      final scope = tester.widget<V3PageEntrance>(
        find
            .ancestor(
              of: find.byType(V3NodesPage),
              matching: find.byType(V3PageEntrance),
            )
            .first,
      );
      expect(scope.animation.value, 1);
      expect(tester.takeException(), isNull);
    },
  );

  testWidgets('dock supports keyboard navigation and activation', (
    tester,
  ) async {
    final c = _Controller();
    await _pump(
      tester,
      c,
      home: Scaffold(
        bottomNavigationBar: V3BottomDock(controller: c, items: kMobilePrimary),
      ),
    );
    await tester.sendKeyEvent(LogicalKeyboardKey.tab);
    await tester.sendKeyEvent(LogicalKeyboardKey.tab);
    await tester.sendKeyEvent(LogicalKeyboardKey.space);
    expect(c.page, AppPage.nodes);
    expect(tester.takeException(), isNull);
  });

  testWidgets('reduced motion stops busy effects and restores the same page', (
    tester,
  ) async {
    final c = _Controller()..status = ConnectionStatus.connecting;
    final media = ValueNotifier(const MediaQueryData(size: Size(900, 700)));
    addTearDown(media.dispose);
    await _pump(tester, c, platform: TargetPlatform.windows, media: media);
    await tester.pump(const Duration(milliseconds: 100));
    final page = tester.element(find.byType(V3DashboardPage));
    media.value = media.value.copyWith(
      disableAnimations: true,
      highContrast: true,
    );
    await tester.pump();
    await tester.pump();
    expect(
      identical(page, tester.element(find.byType(V3DashboardPage))),
      isTrue,
    );
    // The controller's status remains busy; decorative pulse animations stop.
    final paints = tester.widgetList<CustomPaint>(
      find.descendant(
        of: find.byKey(kConnectOrbKey),
        matching: find.byType(CustomPaint),
      ),
    );
    final fx =
        paints
                .firstWhere(
                  (p) => p.painter.runtimeType.toString() == '_OrbFxPainter',
                )
                .painter
            as dynamic;
    expect(fx.haloActive, isFalse);
    expect(fx.rippleActive, isFalse);
    c.setStatus(ConnectionStatus.connected);
    await tester.pump();
    expect(find.text('断开连接'), findsOneWidget);
    for (final glass in find.byType(V3GlassSurface).evaluate()) {
      final filter = find.descendant(
        of: find.byWidget(glass.widget),
        matching: find.byType(BackdropFilter),
      );
      expect(tester.widget<BackdropFilter>(filter).enabled, isFalse);
    }
    final pills = tester.widgetList<AnimatedPositioned>(
      find.byType(AnimatedPositioned),
    );
    expect(pills, isNotEmpty);
    expect(pills.every((p) => p.duration == Duration.zero), isTrue);
    expect(tester.takeException(), isNull);
  });

  testWidgets('desktop core controls and metrics fit the 900x700 viewport', (
    tester,
  ) async {
    final c = _Controller();
    await _pump(tester, c, platform: TargetPlatform.windows);
    await tester.pumpAndSettle();
    for (final label in [
      '我的套餐',
      '本次流量',
      '活动连接',
      '下载速度',
      '上传速度',
      '切换节点',
      '直连',
    ]) {
      final rect = tester.getRect(find.text(label));
      expect(rect.bottom, lessThanOrEqualTo(700), reason: label);
      expect(rect.top, greaterThanOrEqualTo(0), reason: label);
    }
    final metrics = tester.getRect(
      find.byKey(const ValueKey('v3-desktop-metrics')),
    );
    expect(metrics.width, greaterThan(700));
    expect(tester.takeException(), isNull);
  });
}
