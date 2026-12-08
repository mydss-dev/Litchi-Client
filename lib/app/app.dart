import 'dart:io';

import 'package:material_ui/material_ui.dart';
import 'package:forui/forui.dart' show FTheme, FToaster;
import 'package:window_manager/window_manager.dart';

import '../config/app_config.dart';
import '../l10n/generated/app_localizations.dart';
import '../shared/theme/app_radius.dart';
import '../v3/app/v3_shell.dart';
import '../v3/app/v3_window_bootstrap.dart';
import '../v3/theme/v3_palette.dart';
import '../v3/ui/v3_skeleton_scope.dart';
import 'app_controller.dart';

/// Root widget for Litchi V3.
///
/// Business state remains in [AppController], while every rendered product
/// surface comes from the isolated V3 visual layer under `lib/v3/`.
class LitchiApp extends StatefulWidget {
  const LitchiApp({
    super.key,
    this.launchSilently = false,
    this.initialThemeMode,
  });

  final bool launchSilently;
  final ThemeMode? initialThemeMode;

  @override
  State<LitchiApp> createState() => _LitchiAppState();
}

class _LitchiAppState extends State<LitchiApp> {
  final AppController _controller = AppController();

  @override
  void initState() {
    super.initState();
    _controller.init();
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AppScope(
      controller: _controller,
      child: AnimatedBuilder(
        animation: _controller,
        builder: (context, _) {
          return MaterialApp(
            title: AppConfig.appName,
            debugShowCheckedModeBanner: false,
            theme: V3Theme.light(),
            darkTheme: V3Theme.dark(),
            // Opt-in visual acceptance for the canonical dark HTML sheet.
            // Does not overwrite persisted theme settings or affect release
            // builds unless explicitly passed at launch.
            themeMode:
                const bool.fromEnvironment('ELEGANT_HTML_BLUEPRINT') &&
                    (Platform.isAndroid || Platform.isIOS)
                ? ThemeMode.dark
                : _controller.isInitializing
                ? widget.initialThemeMode ?? _controller.themeMode
                : _controller.themeMode,
            // MaterialApp already cross-fades palettes through its internal
            // AnimatedTheme; the linear default reads mechanical, so settle
            // the switch with the same ease every V3 surface uses.
            themeAnimationDuration: const Duration(milliseconds: 220),
            themeAnimationCurve: Curves.easeOutCubic,
            locale: _controller.locale,
            // material_ui ships its own MaterialLocalizations type. The
            // generated AppLocalizations.localizationsDelegates registers
            // flutter_localizations' MaterialLocalizations instead, so on
            // non-English locales material_ui's built-in delegate is skipped
            // (isSupported only accepts 'en') and widgets such as
            // RefreshIndicator throw "No MaterialLocalizations found".
            localizationsDelegates: const <LocalizationsDelegate<dynamic>>[
              AppLocalizations.delegate,
              ...GlobalMaterialLocalizations.delegates,
            ],
            supportedLocales: AppLocalizations.supportedLocales,
            builder: (context, child) {
              Widget content = child ?? const SizedBox.shrink();
              // Forui's toaster wraps the Navigator/Overlay; route changes and
              // existing V3Toast callers keep their current API.
              content = FTheme(
                data: Theme.of(context).brightness == Brightness.dark
                    ? FTheme.neutral.dark.touch
                    : FTheme.neutral.light.touch,
                child: V3SkeletonScope(child: FToaster(child: content)),
              );
              if (Platform.isLinux) content = LinuxWindowClip(child: content);
              // Keep the platform-provided text scaler. Desktop previously
              // forced it to 1.0, which ignored OS accessibility preferences.
              return content;
            },
            home: Scaffold(
              backgroundColor: Platform.isWindows ? null : Colors.transparent,
              body: V3WindowBootstrap(
                child: V3Shell(launchSilently: widget.launchSilently),
              ),
            ),
          );
        },
      ),
    );
  }
}

class LinuxWindowClip extends StatefulWidget {
  const LinuxWindowClip({super.key, required this.child});

  final Widget child;

  @override
  State<LinuxWindowClip> createState() => _LinuxWindowClipState();
}

class _LinuxWindowClipState extends State<LinuxWindowClip> with WindowListener {
  bool _maximized = false;

  @override
  void initState() {
    super.initState();
    windowManager.addListener(this);
    _readWindowState();
  }

  Future<void> _readWindowState() async {
    try {
      final maximized = await windowManager.isMaximized();
      if (mounted && maximized != _maximized) {
        setState(() => _maximized = maximized);
      }
    } catch (_) {
      // Native plugin can be unavailable in widget tests.
    }
  }

  @override
  void dispose() {
    windowManager.removeListener(this);
    super.dispose();
  }

  @override
  void onWindowMaximize() {
    if (!_maximized) setState(() => _maximized = true);
  }

  @override
  void onWindowUnmaximize() {
    if (_maximized) setState(() => _maximized = false);
  }

  @override
  Widget build(BuildContext context) {
    return ClipRRect(
      borderRadius: BorderRadius.circular(_maximized ? 0 : AppRadius.window),
      clipBehavior: Clip.antiAlias,
      child: widget.child,
    );
  }
}
