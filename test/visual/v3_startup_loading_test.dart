import 'dart:async';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:litchi_client/app/app_controller.dart';
import 'package:litchi_client/app/startup_bootstrap.dart';
import 'package:litchi_client/l10n/generated/app_localizations.dart';
import 'package:litchi_client/shared/models/app_models.dart';
import 'package:litchi_client/shared/theme/app_icons.dart';
import 'package:litchi_client/v3/app/v3_startup_view.dart';
import 'package:litchi_client/v3/pages/v3_account_page.dart';
import 'package:litchi_client/v3/pages/v3_dashboard_page.dart';
import 'package:litchi_client/v3/pages/v3_nodes_page.dart';
import 'package:litchi_client/v3/pages/v3_shop_page.dart';
import 'package:litchi_client/v3/pages/v3_settings_page.dart';
import 'package:litchi_client/v3/theme/v3_palette.dart';
import 'package:litchi_client/v3/ui/v3_components.dart';
import 'package:litchi_client/v3/ui/v3_empty_state.dart';
import 'package:litchi_client/v3/ui/v3_skeleton_scope.dart';
import 'v3_visual_fixture.dart';

class _SettingsController extends VisualV3Controller {
  _SettingsController() : super(AppPage.settings);
  int calls = 0;
  @override
  Future<String?> setKillSwitch(bool value) async {
    calls++;
    return calls == 1 ? '测试：系统未能应用设置' : null;
  }
}

class _CachedWithoutSummary extends VisualV3Controller {
  _CachedWithoutSummary() : super(AppPage.dashboard, initialLoading: true);
  @override
  bool get hasAccountSummary => false;
}

class _Cold extends VisualV3Controller {
  _Cold() : super(AppPage.account);
  bool loading = true;
  bool summary = false;
  String? error;
  @override
  bool get hasAccountSummary => summary;
  @override
  bool get isInitialLoading => loading;
  @override
  String? get dataLoadError => error;
  @override
  List<NodeModel> get nodes => const [];
  void update({required bool loading, bool summary = false, String? error}) {
    this.loading = loading;
    this.summary = summary;
    this.error = error;
    notifyListeners();
  }
}

Widget _app(VisualV3Controller controller, Widget page) => AppScope(
  controller: controller,
  child: MaterialApp(
    theme: V3Theme.light(),
    locale: const Locale('zh'),
    localizationsDelegates: const [
      AppLocalizations.delegate,
      ...GlobalMaterialLocalizations.delegates,
    ],
    supportedLocales: AppLocalizations.supportedLocales,
    home: Scaffold(body: page),
  ),
);

void main() {
  testWidgets(
    'desktop cached connection stays available without inventing quota',
    (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.windows;
      await tester.binding.setSurfaceSize(const Size(900, 700));
      final c = _CachedWithoutSummary();
      addTearDown(() {
        c.disposeVisual();
        debugDefaultTargetPlatformOverride = null;
      });
      addTearDown(() => tester.binding.setSurfaceSize(null));
      await tester.pumpWidget(_app(c, const V3DashboardPage()));
      await tester.pump();
      expect(find.text('套餐信息待同步'), findsOneWidget);
      expect(find.textContaining('383.6'), findsNothing);
      expect(find.byKey(kConnectOrbKey), findsOneWidget);
      expect(tester.takeException(), isNull);
    },
  );

  testWidgets(
    'desktop startup exposes window actions while preparation waits',
    (tester) async {
      final gate = Completer<void>();
      await tester.pumpWidget(
        StartupBootstrap(
          desktopWindow: true,
          prepare: (_) => gate.future,
          application: (_) => const SizedBox(),
        ),
      );
      expect(find.byIcon(AppIcons.remove), findsOneWidget);
      expect(find.byIcon(AppIcons.close), findsOneWidget);
      gate.complete();
      await tester.pump();
      expect(find.byType(V3StartupView), findsNothing);
    },
  );
  testWidgets(
    'settings failure remains visible and retry repeats the actual action',
    (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.windows;
      await tester.binding.setSurfaceSize(const Size(900, 700));
      final c = _SettingsController();
      addTearDown(() {
        c.disposeVisual();
        debugDefaultTargetPlatformOverride = null;
      });
      addTearDown(() => tester.binding.setSurfaceSize(null));
      await tester.pumpWidget(_app(c, const V3SettingsPage()));
      await tester.pumpAndSettle();
      final toggle = find.byKey(const ValueKey('v3-kill-switch'));
      await tester.ensureVisible(toggle);
      await tester.tap(toggle);
      await tester.pump();
      await tester.pump(const Duration(seconds: 5));
      expect(c.calls, 1);
      expect(find.textContaining('测试：系统未能应用设置'), findsOneWidget);
      final retry = find.text('重试');
      await tester.ensureVisible(retry);
      await tester.tap(retry);
      await tester.pump();
      expect(c.calls, 2);
      expect(find.textContaining('测试：系统未能应用设置'), findsNothing);
      await tester.pumpWidget(const SizedBox());
      await tester.pump(const Duration(seconds: 5));
      expect(tester.takeException(), isNull);
    },
  );

  testWidgets(
    'high contrast, hidden pages and paused app mute shared skeletons',
    (tester) async {
      final media = ValueNotifier(const MediaQueryData(highContrast: true));
      final ticking = ValueNotifier(true);
      addTearDown(media.dispose);
      addTearDown(ticking.dispose);
      await tester.pumpWidget(
        MaterialApp(
          theme: V3Theme.light(),
          home: V3SkeletonScope(
            child: ValueListenableBuilder<MediaQueryData>(
              valueListenable: media,
              builder: (_, data, _) => MediaQuery(
                data: data,
                child: ValueListenableBuilder<bool>(
                  valueListenable: ticking,
                  builder: (_, enabled, _) => TickerMode(
                    enabled: enabled,
                    child: const V3SkeletonBlock(height: 30),
                  ),
                ),
              ),
            ),
          ),
        ),
      );
      await tester.pump();
      expect(tester.binding.transientCallbackCount, 0);
      media.value = const MediaQueryData();
      await tester.pump();
      await tester.pump();
      expect(tester.binding.transientCallbackCount, 1);
      ticking.value = false;
      await tester.pump();
      await tester.pump();
      expect(tester.binding.transientCallbackCount, 0);
      ticking.value = true;
      await tester.pump();
      await tester.pump();
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.paused);
      await tester.pump();
      expect(tester.binding.transientCallbackCount, 0);
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
      await tester.pump();
      await tester.pump();
      expect(tester.binding.transientCallbackCount, 1);
      await tester.pumpWidget(const SizedBox());
      await tester.pump();
      expect(tester.takeException(), isNull);
    },
  );
  testWidgets('first frame exists before preparation; no minimum brand delay', (
    tester,
  ) async {
    final gate = Completer<void>();
    int constructed = 0;
    ValueChanged<V3StartupPhase>? report;
    await tester.pumpWidget(
      StartupBootstrap(
        prepare: (value) {
          report = value;
          return gate.future;
        },
        application: (_) {
          constructed++;
          return const SizedBox(key: Key('ready'));
        },
      ),
    );
    expect(find.byType(V3StartupView), findsOneWidget);
    expect(constructed, 0);
    report!(V3StartupPhase.assets);
    await tester.pump();
    expect(
      tester.widget<V3StartupView>(find.byType(V3StartupView)).phase,
      V3StartupPhase.assets,
    );
    gate.complete();
    await tester.pump();
    expect(find.byKey(const Key('ready')), findsOneWidget);
    expect(constructed, 1);
  });

  testWidgets('startup failure is persistent and retries only on action', (
    tester,
  ) async {
    int calls = 0;
    await tester.pumpWidget(
      StartupBootstrap(
        prepare: (_) async {
          calls++;
          if (calls == 1) throw StateError('test');
        },
        application: (_) => const SizedBox(key: Key('ready')),
      ),
    );
    await tester.pump();
    await tester.pump(const Duration(seconds: 5));
    expect(calls, 1);
    expect(
      tester.widget<V3StartupView>(find.byType(V3StartupView)).failed,
      isTrue,
    );
    await tester.tap(find.byType(FilledButton));
    await tester.pump();
    expect(calls, 2);
    expect(find.byKey(const Key('ready')), findsOneWidget);
  });

  testWidgets('reduced motion startup stays static with written status', (
    tester,
  ) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: V3Theme.light(),
        home: const MediaQuery(
          data: MediaQueryData(disableAnimations: true),
          child: V3StartupView(animateEntrance: true),
        ),
      ),
    );
    final tween = tester.widget<TweenAnimationBuilder<double>>(
      find.byType(TweenAnimationBuilder<double>),
    );
    expect(tween.duration, Duration.zero);
    expect(find.byType(CircularProgressIndicator), findsNothing);
    expect(find.text('正在恢复账户与连接…'), findsOneWidget);
  });

  for (final dashboard in [true, false]) {
    testWidgets(
      '${dashboard ? 'dashboard' : 'account'} cold -> error -> retry -> data',
      (tester) async {
        final c = _Cold();
        addTearDown(c.disposeVisual);
        await tester.pumpWidget(
          _app(c, dashboard ? const V3DashboardPage() : const V3AccountPage()),
        );
        expect(find.byType(V3SkeletonBlock), findsWidgets);
        expect(find.textContaining('128.80'), findsNothing);
        c.update(loading: false, error: '测试网络错误');
        await tester.pump();
        expect(find.byType(V3SkeletonBlock), findsNothing);
        expect(find.byType(V3EmptyState), findsOneWidget);
        await tester.tap(find.text('重试'));
        expect(c.refreshDataCalls, 1);
        c.update(loading: true);
        await tester.pump();
        expect(find.byType(V3SkeletonBlock), findsWidgets);
        c.update(loading: false, summary: true);
        await tester.pump();
        expect(find.byType(V3SkeletonBlock), findsNothing);
        expect(find.byType(V3EmptyState), findsNothing);
        expect(tester.takeException(), isNull);
      },
    );
  }

  for (final shop in [true, false]) {
    testWidgets('cached ${shop ? 'plans' : 'nodes'} survive initial refresh', (
      tester,
    ) async {
      final c = VisualV3Controller(
        shop ? AppPage.shop : AppPage.nodes,
        initialLoading: true,
      );
      addTearDown(c.disposeVisual);
      await tester.pumpWidget(
        _app(c, shop ? const V3ShopPage() : const V3NodesPage()),
      );
      await tester.pump();
      expect(find.byType(V3SkeletonBlock), findsNothing);
      expect(find.textContaining('正在更新'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });
  }

  testWidgets('money is exact on first frame and during updates', (
    tester,
  ) async {
    final value = ValueNotifier(128.80);
    addTearDown(value.dispose);
    await tester.pumpWidget(
      MaterialApp(
        home: ValueListenableBuilder<double>(
          valueListenable: value,
          builder: (_, amount, _) => V3RollingMoney(value: amount, symbol: '¥'),
        ),
      ),
    );
    expect(find.text('¥128.80'), findsOneWidget);
    value.value = 30.25;
    await tester.pump(const Duration(milliseconds: 80));
    expect(find.text('¥30.25'), findsOneWidget);
  });

  testWidgets(
    'shared skeleton clock stops for reduced motion and when unused',
    (tester) async {
      final reduced = ValueNotifier(false);
      final visible = ValueNotifier(true);
      addTearDown(reduced.dispose);
      addTearDown(visible.dispose);
      await tester.pumpWidget(
        MaterialApp(
          theme: V3Theme.light(),
          home: V3SkeletonScope(
            child: ValueListenableBuilder<bool>(
              valueListenable: reduced,
              builder: (_, reduce, _) => MediaQuery(
                data: MediaQueryData(disableAnimations: reduce),
                child: ValueListenableBuilder<bool>(
                  valueListenable: visible,
                  builder: (_, show, _) => show
                      ? const Column(
                          children: [
                            V3SkeletonBlock(height: 18),
                            V3SkeletonBlock(height: 24),
                          ],
                        )
                      : const SizedBox(),
                ),
              ),
            ),
          ),
        ),
      );
      await tester.pump(const Duration(milliseconds: 100));
      expect(
        tester.getSize(find.byType(V3SkeletonBlock).first).width,
        greaterThan(0),
        reason: 'unsized skeletons must fill their content column',
      );
      expect(tester.binding.transientCallbackCount, 1);
      reduced.value = true;
      await tester.pump();
      await tester.pump();
      expect(tester.binding.transientCallbackCount, 0);
      reduced.value = false;
      await tester.pump();
      await tester.pump();
      expect(tester.binding.transientCallbackCount, 1);
      visible.value = false;
      await tester.pump();
      await tester.pump();
      expect(tester.binding.transientCallbackCount, 0);
      await tester.pumpWidget(const SizedBox());
      expect(tester.takeException(), isNull);
    },
  );
}
