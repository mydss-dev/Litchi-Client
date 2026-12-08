import 'package:material_ui/material_ui.dart';

import '../../app/app_controller.dart';
import '../theme/v3_palette.dart';
import 'v3_locale_copy.dart';

/// Background refresh keeps the current content usable and names failures.
class V3DataRefreshNotice extends StatelessWidget {
  const V3DataRefreshNotice({super.key, required this.controller});
  final AppController controller;

  @override
  Widget build(BuildContext context) {
    final busy = controller.isRefreshingData || controller.isInitialLoading;
    final error = controller.dataLoadError;
    if (!busy && error == null) return const SizedBox.shrink();
    final p = V3Palette.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: Semantics(
        liveRegion: true,
        child: V3RefreshNoticeBody(
          busy: busy,
          message: busy
              ? v3Copy(
                  context,
                  zh: '正在更新，当前内容仍可使用',
                  en: 'Updating. Current content is available.',
                  tw: '正在更新，目前內容仍可使用',
                )
              : error!,
          color: error == null ? p.inkMuted : p.dangerInk,
          onRetry: busy ? null : controller.refreshData,
        ),
      ),
    );
  }
}

class V3RefreshNoticeBody extends StatelessWidget {
  const V3RefreshNoticeBody({
    super.key,
    required this.message,
    required this.color,
    this.busy = false,
    this.onRetry,
  });
  final String message;
  final Color color;
  final bool busy;
  final VoidCallback? onRetry;

  @override
  Widget build(BuildContext context) => Row(
    children: [
      if (busy) ...[
        const SizedBox(
          width: 16,
          height: 16,
          child: CircularProgressIndicator(strokeWidth: 2),
        ),
        const SizedBox(width: 10),
      ],
      Expanded(
        child: Text(message, style: TextStyle(color: color, fontSize: 12)),
      ),
      if (onRetry != null)
        TextButton(
          onPressed: onRetry,
          child: Text(v3Copy(context, zh: '重试', en: 'Retry', tw: '重試')),
        ),
    ],
  );
}
