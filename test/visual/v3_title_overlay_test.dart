import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:litchi_client/app/app_controller.dart';
import 'package:litchi_client/l10n/app_locale_preference.dart';
import 'package:litchi_client/l10n/generated/app_localizations.dart';
import 'package:litchi_client/v3/app/v3_shell.dart';
import 'package:litchi_client/v3/theme/v3_palette.dart';

import 'v3_visual_fixture.dart';
import 'package:litchi_client/shared/theme/app_icons.dart';

/// The visual fixture pins `themeMode` to light for stable goldens, so the
/// theme assertion records the setter call instead of reading the pinned
/// getter; language has no pin and round-trips through the real settings.
class _OverlayFixture extends VisualV3Controller {
  _OverlayFixture(super.page);

  ThemeMode? requestedTheme;
  @override
  void setThemeMode(ThemeMode mode) {
    requestedTheme = mode;
    super.setThemeMode(mode);
  }
}

/// The floating title strip's quick controls must actually drive the
/// controller: the sun/moon toggle flips the theme mode, and the language
/// face opens a menu whose picks write the locale preference.
void main() {
  testWidgets('desktop tray installs brand assets and localized menu, then cleans up', (tester) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.windows;
    const channel = MethodChannel('tray_manager');
    final calls = <MethodCall>[];
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, (call) async {
      calls.add(call);
      return null;
    });
    try {
      await _run(tester);
      final icon = calls.firstWhere((call) => call.method == 'setIcon');
      expect((icon.arguments as Map)['iconPath'], contains('tray_icon.ico'));
      final menu = calls.firstWhere((call) => call.method == 'setContextMenu');
      expect(menu.arguments.toString(), contains('退出'));
      expect(calls.any((call) => call.method == 'setToolTip'), isTrue);
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pumpAndSettle();
      expect(calls.any((call) => call.method == 'destroy'), isTrue);
    } finally {
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, null);
      debugDefaultTargetPlatformOverride = null;
    }
  });
  testWidgets('title strip quick controls drive theme and language', (
    tester,
  ) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.windows;
    try {
      await _run(tester);
    } finally {
      debugDefaultTargetPlatformOverride = null;
    }
  });
}

Future<void> _run(WidgetTester tester) async {
  await tester.binding.setSurfaceSize(const Size(900, 700));
  addTearDown(() => tester.binding.setSurfaceSize(null));
  final controller = _OverlayFixture(AppPage.dashboard);
  addTearDown(controller.disposeVisual);
  await tester.pumpWidget(
    MaterialApp(
      locale: const Locale('zh'),
      theme: V3Theme.light(),
      localizationsDelegates: const [AppLocalizations.delegate, ...GlobalMaterialLocalizations.delegates],
      supportedLocales: AppLocalizations.supportedLocales,
      home: AppScope(controller: controller, child: const V3Shell()),
    ),
  );
  await tester.pumpAndSettle();

  // Light mode shows the moon; tapping it commits an explicit dark mode.
  await tester.tap(find.byIcon(AppIcons.sleep));
  await tester.pump();
  expect(controller.requestedTheme, ThemeMode.dark);

  // The language face (a compact CN/TW/EN code) opens the preference menu;
  // each option is labelled in its own tongue, and picking one writes the
  // preference and flips the face to the picked code.
  await tester.tap(find.text('CN'));
  await tester.pumpAndSettle();
  expect(find.text('简体中文'), findsOneWidget);
  expect(find.text('繁體中文'), findsOneWidget);
  expect(find.text('English'), findsOneWidget);
  await tester.tap(find.text('English'));
  await tester.pumpAndSettle();
  expect(controller.language, AppLocalePreference.english);
  expect(find.text('EN'), findsOneWidget);
}
