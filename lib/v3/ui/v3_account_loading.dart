import 'package:material_ui/material_ui.dart';

import '../../app/app_controller.dart';
import '../../shared/theme/app_icons.dart';
import 'v3_components.dart';
import 'v3_empty_state.dart';
import 'v3_locale_copy.dart';
import 'v3_mobile_components.dart';

/// Summary-free accounts must not paint a fabricated balance or plan.
class V3AccountLoading extends StatelessWidget {
  const V3AccountLoading({
    super.key,
    required this.controller,
    required this.title,
    this.connection = false,
  });
  final AppController controller;
  final String title;
  final bool connection;

  @override
  Widget build(BuildContext context) {
    final loading = controller.isInitialLoading || controller.isRefreshingData;
    return SingleChildScrollView(
      physics: const AlwaysScrollableScrollPhysics(),
      padding: V3MobileDesign.secondaryInsets(context),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          V3PageHeader(
            title: title,
            subtitle: v3Copy(
              context,
              zh: '账户与订阅',
              en: 'Account and subscription',
              tw: '帳戶與訂閱',
            ),
          ),
          const SizedBox(height: 20),
          if (!loading)
            V3EmptyState(
              icon: AppIcons.error,
              title: v3Copy(
                context,
                zh: '账户数据暂不可用',
                en: 'Account data unavailable',
                tw: '帳戶資料暫時無法使用',
              ),
              subtitle:
                  controller.dataLoadError ??
                  v3Copy(
                    context,
                    zh: '请刷新账户数据后继续。',
                    en: 'Refresh your account to continue.',
                    tw: '請重新整理帳戶資料後繼續。',
                  ),
              actionLabel: v3Copy(context, zh: '重试', en: 'Retry', tw: '重試'),
              onAction: controller.refreshData,
            )
          else
            Semantics(
              liveRegion: true,
              label: v3Copy(
                context,
                zh: '正在加载账户数据',
                en: 'Loading account data',
                tw: '正在載入帳戶資料',
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  V3Panel(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        V3SkeletonBlock(
                          width: connection ? 76 : 48,
                          height: connection ? 76 : 48,
                          radius: 24,
                        ),
                        const SizedBox(height: 20),
                        const V3SkeletonBlock(width: 160, height: 20),
                        const SizedBox(height: 12),
                        const V3SkeletonBlock(width: 100, height: 12),
                        const SizedBox(height: 24),
                        const V3SkeletonBlock(height: 44),
                      ],
                    ),
                  ),
                  const SizedBox(height: 14),
                  const V3Panel(
                    child: Column(
                      children: [
                        V3SkeletonBlock(height: 18),
                        SizedBox(height: 16),
                        V3SkeletonBlock(height: 8),
                        SizedBox(height: 20),
                        V3SkeletonBlock(height: 18),
                      ],
                    ),
                  ),
                ],
              ),
            ),
        ],
      ),
    );
  }
}
