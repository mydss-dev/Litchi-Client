import 'package:material_ui/material_ui.dart';

import '../../config/app_config.dart';
import '../theme/v3_motion.dart';
import '../theme/v3_palette.dart';
import '../ui/v3_locale_copy.dart';

enum V3StartupPhase { configuration, assets, session }

/// A real preparation stage, never a simulated progress percentage.
class V3StartupView extends StatelessWidget {
  const V3StartupView({
    super.key,
    this.phase = V3StartupPhase.session,
    this.animateEntrance = false,
    this.failed = false,
    this.onRetry,
  });

  final V3StartupPhase phase;
  final bool animateEntrance;
  final bool failed;
  final VoidCallback? onRetry;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final reduced = v3ReducedMotion(context);
    final status = failed
        ? v3Copy(
            context,
            zh: '启动准备失败，请重试',
            en: 'Startup could not complete. Try again.',
            tw: '啟動準備失敗，請重試',
          )
        : switch (phase) {
            V3StartupPhase.configuration => v3Copy(
              context,
              zh: '正在读取安全配置…',
              en: 'Reading secure configuration…',
              tw: '正在讀取安全設定…',
            ),
            V3StartupPhase.assets => v3Copy(
              context,
              zh: '正在准备界面资源…',
              en: 'Preparing interface assets…',
              tw: '正在準備介面資源…',
            ),
            V3StartupPhase.session => v3Copy(
              context,
              zh: '正在恢复账户与连接…',
              en: 'Restoring account and connection…',
              tw: '正在恢復帳戶與連線…',
            ),
          };
    return ColoredBox(
      color: p.canvas,
      child: Center(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(28),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TweenAnimationBuilder<double>(
                tween: Tween(
                  begin: animateEntrance && !reduced ? 0 : 1,
                  end: 1,
                ),
                duration: reduced ? Duration.zero : V3Motion.startup,
                curve: Curves.easeOutCubic,
                builder: (context, value, child) => Opacity(
                  opacity: value,
                  child: Transform.translate(
                    offset: Offset(0, 5 * (1 - value)),
                    child: Transform.scale(
                      scale: .97 + .03 * value,
                      child: child,
                    ),
                  ),
                ),
                child: ExcludeSemantics(
                  child: ClipRRect(
                    borderRadius: BorderRadius.circular(18),
                    child: Image.asset(
                      'assets/images/app_icon.png',
                      width: 64,
                      height: 64,
                    ),
                  ),
                ),
              ),
              const SizedBox(height: 18),
              Text(
                AppConfig.appName,
                textAlign: TextAlign.center,
                style: TextStyle(
                  color: p.ink,
                  fontSize: 18,
                  fontWeight: FontWeight.w700,
                ),
              ),
              const SizedBox(height: 20),
              Semantics(
                liveRegion: true,
                child: Text(
                  status,
                  textAlign: TextAlign.center,
                  style: TextStyle(
                    color: failed ? p.dangerInk : p.inkMuted,
                    fontSize: 12,
                  ),
                ),
              ),
              if (failed && onRetry != null) ...[
                const SizedBox(height: 16),
                FilledButton(
                  onPressed: onRetry,
                  child: Text(v3Copy(context, zh: '重试', en: 'Retry', tw: '重試')),
                ),
              ] else if (!reduced && !failed) ...[
                const SizedBox(height: 14),
                SizedBox(
                  width: 18,
                  height: 18,
                  child: CircularProgressIndicator(
                    strokeWidth: 2,
                    color: p.lycheeInk,
                  ),
                ),
              ],
            ],
          ),
        ),
      ),
    );
  }
}
