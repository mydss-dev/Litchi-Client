import 'package:material_ui/material_ui.dart';
import 'package:window_manager/window_manager.dart';

import '../l10n/generated/app_localizations.dart';
import '../shared/services/secure_logger.dart';
import '../v3/app/v3_startup_view.dart';
import '../v3/theme/v3_palette.dart';
import '../v3/ui/v3_locale_copy.dart';
import '../shared/theme/app_icons.dart';

/// Shows Flutter immediately while trusted configuration and assets prepare.
/// The application/controller is constructed only after preparation succeeds.
class StartupBootstrap extends StatefulWidget {
  const StartupBootstrap({
    super.key,
    required this.prepare,
    required this.application,
    this.themeMode = ThemeMode.system,
    this.locale,
    this.desktopWindow = false,
  });

  final Future<void> Function(ValueChanged<V3StartupPhase>) prepare;
  final WidgetBuilder application;
  final ThemeMode themeMode;
  final Locale? locale;
  final bool desktopWindow;

  @override
  State<StartupBootstrap> createState() => _StartupBootstrapState();
}

class _StartupBootstrapState extends State<StartupBootstrap> {
  V3StartupPhase _phase = V3StartupPhase.configuration;
  bool _ready = false;
  bool _failed = false;
  bool _working = false;

  @override
  void initState() {
    super.initState();
    // Ensure the first Flutter frame is available before network preparation.
    WidgetsBinding.instance.addPostFrameCallback((_) => _prepare());
  }

  Future<void> _prepare() async {
    if (_working || !mounted) return;
    _working = true;
    setState(() {
      _failed = false;
      _phase = V3StartupPhase.configuration;
    });
    try {
      await widget.prepare((phase) {
        if (mounted) setState(() => _phase = phase);
      });
      if (mounted) setState(() => _ready = true);
    } catch (error) {
      SecureLogger.warn('Startup preparation failed', error);
      if (mounted) setState(() => _failed = true);
    } finally {
      _working = false;
    }
  }

  @override
  Widget build(BuildContext context) {
    if (_ready) return widget.application(context);
    return MaterialApp(
      debugShowCheckedModeBanner: false,
      locale: widget.locale,
      theme: V3Theme.light(),
      darkTheme: V3Theme.dark(),
      themeMode: widget.themeMode,
      localizationsDelegates: const [
        AppLocalizations.delegate,
        ...GlobalMaterialLocalizations.delegates,
      ],
      supportedLocales: AppLocalizations.supportedLocales,
      home: Scaffold(
        body: Stack(
          fit: StackFit.expand,
          children: [
            SafeArea(
              child: V3StartupView(
                phase: _phase,
                animateEntrance: true,
                failed: _failed,
                onRetry: _prepare,
              ),
            ),
            if (widget.desktopWindow)
              Positioned(
                top: 0,
                left: 0,
                right: 0,
                child: Builder(
                  builder: (context) => DragToMoveArea(
                    child: SizedBox(
                      height: 44,
                      child: Row(
                        children: [
                          const Spacer(),
                          IconButton(
                            onPressed: () => windowManager.minimize(),
                            tooltip: v3Copy(
                              context,
                              zh: '最小化',
                              en: 'Minimize',
                              tw: '最小化',
                            ),
                            icon: const Icon(AppIcons.remove, size: 18),
                          ),
                          IconButton(
                            onPressed: () => windowManager.close(),
                            tooltip: v3Copy(
                              context,
                              zh: '关闭',
                              en: 'Close',
                              tw: '關閉',
                            ),
                            icon: const Icon(AppIcons.close, size: 18),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }
}
