import 'dart:math' as math;

import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/app_controller.dart';
import '../../shared/models/app_models.dart';
import '../theme/v3_motion.dart';
import '../theme/v3_palette.dart';
import '../ui/v3_components.dart';
import 'v3_empty_state.dart';
import 'v3_locale_copy.dart';
import 'v3_latency_tier.dart';
import 'v3_node_tags.dart';
import 'v3_sheet.dart';
import 'v3_toast.dart';
import '../../shared/theme/app_icons.dart';

/// Pick a node without leaving the current page.
class V3NodePicker extends StatefulWidget {
  const V3NodePicker({super.key});

  static Future<void> show(BuildContext context) => showV3Sheet<void>(
    context,
    title: v3Copy(context, zh: '切换节点', en: 'Change node', tw: '切換節點'),
    builder: (_) => const V3NodePicker(),
  );

  @override
  State<V3NodePicker> createState() => _V3NodePickerState();
}

class _V3NodePickerState extends State<V3NodePicker> {
  // Same reason as the nodes overview: 清空搜索 must empty the visible field,
  // not only the query state behind it.
  final _queryCtrl = TextEditingController();
  String _query = '';
  String? _pending;
  String? _testingNodeId;

  @override
  void dispose() {
    _queryCtrl.dispose();
    super.dispose();
  }

  Future<void> _select(
    String id,
    Future<String?> Function() action,
    String success,
  ) async {
    if (_pending != null) return;
    final navigator = Navigator.of(context);
    final overlay = Overlay.of(context, rootOverlay: true);
    // Resolve locale before awaiting. A failed request must not use a stale context.
    final failureMessage = v3Copy(
      context,
      zh: '操作失败，请检查网络后重试。',
      en: 'Operation failed. Check your network and retry.',
      tw: '操作失敗，請檢查網路後重試。',
    );
    setState(() => _pending = id);
    String? error;
    try {
      error = await action();
    } catch (_) {
      error = failureMessage;
    }
    if (!mounted) return;
    if (error == null) {
      navigator.pop();
      // Root overlay outlives the picker sheet, so feedback stays visible.
      V3Toast.showInOverlay(overlay, success, type: V3ToastType.success);
    } else {
      V3Toast.showInOverlay(overlay, error, type: V3ToastType.error);
      setState(() => _pending = null);
    }
  }

  Future<void> _testNode(String id) async {
    final controller = AppScope.read(context);
    if (_testingNodeId != null || controller.isLatencyTesting) return;
    final overlay = Overlay.of(context, rootOverlay: true);
    final failureText = v3Copy(context,
      zh: '测速失败或节点超时',
      en: 'Test failed or node timed out',
      tw: '測速失敗或節點逾時');
    setState(() => _testingNodeId = id);
    try {
      final ok = await controller.testLatencies(ids: {id});
      if (!ok && mounted) {
        V3Toast.showInOverlay(overlay, failureText,
          type: V3ToastType.warning);
      }
    } catch (_) {
      if (mounted) {
        V3Toast.showInOverlay(overlay, failureText,
          type: V3ToastType.warning);
      }
    } finally {
      if (mounted) setState(() => _testingNodeId = null);
    }
  }

  @override
  Widget build(BuildContext context) {
    final controller = AppScope.of(context);
    final query = _query.trim().toLowerCase();
    final nodes = controller.nodes
        .where(
          (node) =>
              query.isEmpty ||
              node.name.toLowerCase().contains(query) ||
              node.englishName.toLowerCase().contains(query) ||
              node.code.toLowerCase().contains(query) ||
              node.tags.any((tag) => tag.toLowerCase().contains(query)),
        )
        .toList();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          children: [
            Expanded(
              child: TextField(
                controller: _queryCtrl,
                autofocus: true,
                decoration: InputDecoration(
                  prefixIcon: const Icon(AppIcons.search),
                  hintText: v3Copy(
                    context,
                    zh: '搜索节点',
                    en: 'Search nodes',
                    tw: '搜尋節點',
                  ),
                ),
                onChanged: (value) => setState(() => _query = value),
              ),
            ),
            const SizedBox(width: 10),
            SizedBox(
              height: 48,
              child: OutlinedButton.icon(
                key: const Key('v3-node-speed-test'),
                onPressed:
                    controller.isLatencyTesting ||
                        _pending != null ||
                        controller.nodes.isEmpty
                    ? null
                    : () async {
                        final overlay = Overlay.of(context, rootOverlay: true);
                        final failureText = v3Copy(
                          context,
                          zh: '测速失败或所有节点超时',
                          en: 'Test failed or all nodes timed out',
                          tw: '測速失敗或所有節點逾時',
                        );
                        final ok = await controller.testLatencies();
                        if (!ok && mounted) {
                          V3Toast.showInOverlay(
                            overlay,
                            failureText,
                            type: V3ToastType.warning,
                          );
                        }
                      },
                icon: controller.isLatencyTesting
                    ? const SizedBox(
                        width: 16,
                        height: 16,
                        child: CircularProgressIndicator(strokeWidth: 2),
                      )
                    : const Icon(AppIcons.zap, size: 17),
                label: Text(v3Copy(context, zh: '测速', en: 'Test', tw: '測速')),
              ),
            ),
          ],
        ),
        const SizedBox(height: 16),
        V3AutoRouteRow(
          controller: controller,
          busy: _pending == 'auto',
          // Tapping the already-active option confirms it and closes the
          // sheet; only switching TO auto needs the API round-trip.
          onTap: _pending != null
              ? null
              : controller.autoSelected
              ? () => Navigator.of(context).pop()
              : () => _select(
                  'auto',
                  controller.selectAuto,
                  v3Copy(
                    context,
                    zh: '已选择自动节点，请在连接页确认连接状态。',
                    en: 'Automatic node selected. Confirm your connection on the connection page.',
                    tw: '已選擇自動節點，請至連線頁確認連線狀態。',
                  ),
                ),
        ),
        const SizedBox(height: 12),
        if (controller.isInitialLoading && controller.nodes.isEmpty)
          // Same loading rule as the nodes overview: row skeletons, not a
          // false 'no nodes' verdict while the first load runs.
          for (var i = 0; i < 3; i++) const V3NodeSkeletonRow()
        else if (controller.dataLoadError != null && controller.nodes.isEmpty)
          // Failure is not emptiness: name the error and offer the retry.
          V3EmptyState(
            icon: AppIcons.error,
            title: v3Copy(
              context,
              zh: '节点加载失败',
              en: 'Could not load nodes',
              tw: '節點載入失敗',
            ),
            subtitle: controller.dataLoadError!,
            actionLabel: v3Copy(context, zh: '重试', en: 'Retry', tw: '重試'),
            onAction: controller.refreshData,
          )
        else if (nodes.isEmpty)
          V3EmptyState(
            icon: controller.nodes.isEmpty
                ? AppIcons.globeOff
                : AppIcons.searchOff,
            title: controller.nodes.isEmpty
                ? v3Copy(context,
                    zh: '暂无可用节点',
                    en: 'No nodes available',
                    tw: '暫無可用節點')
                : v3Copy(context,
                    zh: '没有匹配的节点',
                    en: 'No matching nodes',
                    tw: '沒有符合的節點'),
            subtitle: controller.nodes.isEmpty
                ? v3Copy(context,
                    zh: '刷新订阅后，节点会出现在这里。',
                    en: 'Refresh your subscription and they will appear here.',
                    tw: '重新整理訂閱後，節點會顯示在這裡。')
                : v3Copy(context,
                    zh: '换个关键词，或清空搜索查看全部。',
                    en: 'Try another keyword, or clear the search.',
                    tw: '換個關鍵詞，或清空搜尋查看全部。'),
            actionLabel: controller.nodes.isEmpty
                ? v3Copy(context, zh: '刷新订阅', en: 'Refresh', tw: '重新整理訂閱')
                : v3Copy(context, zh: '清空搜索', en: 'Clear search', tw: '清空搜尋'),
            onAction: controller.nodes.isEmpty
                ? () => controller.refreshData()
                : () {
                    _queryCtrl.clear();
                    setState(() => _query = '');
                  },
          )
        else
          for (final node in nodes)
            Padding(
              padding: const EdgeInsets.only(bottom: 8),
              child: V3NodeRow(
                node: node,
                controller: controller,
                busy: _pending == node.id,
                testing: _testingNodeId == node.id,
                onTest: _pending != null || controller.isLatencyTesting
                    ? null
                    : () => _testNode(node.id),
                onTap: _pending != null
                    ? null
                    : !controller.autoSelected &&
                          controller.currentNode.id == node.id
                    // Already the current node: tapping confirms and closes.
                    ? () => Navigator.of(context).pop()
                    : () => _select(
                        node.id,
                        () => controller.setCurrentNode(node),
                        v3Copy(
                          context,
                          zh: '已选择 ${node.name}，请在连接页确认连接状态。',
                          en: '${node.name} selected. Confirm your connection on the connection page.',
                          tw: '已選擇 ${node.name}，請至連線頁確認連線狀態。',
                        ),
                      ),
              ),
            ),
      ],
    );
  }
}

/// The "let the app decide" row, above the list of nodes.
class V3AutoRouteRow extends StatelessWidget {
  const V3AutoRouteRow({
    super.key,
    required this.controller,
    required this.onTap,
    required this.busy,
  });
  final AppController controller;
  final VoidCallback? onTap;
  final bool busy;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final active = controller.autoSelected;
    // Screen readers cannot read the selection from the tint alone: the
    // active route announces as selected (same rule as V3NodeRow below).
    return Semantics(
      container: true,
      selected: active,
      child: AnimatedContainer(
      duration: v3ReducedMotion(context)
          ? Duration.zero
          : V3Motion.fast,
      curve: V3Motion.ease,
      decoration: BoxDecoration(
        // Same selection language as V3NodeRow: green-tinted surface, no
        // high-contrast full border, one 35% green glow edge.
        color: active
            ? Color.alphaBlend(p.success.withValues(alpha: .12), p.surfaceRaised)
            : p.surfaceRaised,
        borderRadius: BorderRadius.circular(V3Radius.card),
        border: Border.all(
          color: active
              ? p.success.withValues(alpha: .35)
              : Colors.transparent,
        ),
      ),
      // V3Pressable rides inside the opaque fill so the press ink lands above
      // it instead of vanishing on the sheet Material below; the padding rides
      // inside the pressable so that ink covers the full row rect.
      child: V3Pressable(
        borderRadius: BorderRadius.circular(V3Radius.card),
        hoverTint: p.ink.withValues(alpha: 0.08),
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 13),
          child: Row(
            children: [
              Container(
                width: 38,
                height: 38,
                decoration: BoxDecoration(
                  color: p.surfaceRaised,
                  borderRadius: BorderRadius.circular(V3Radius.control),
                ),
                child: Icon(
                  AppIcons.sparkles,
                  color: active ? p.lycheeInk : p.ink,
                  size: 19,
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      v3Copy(
                        context,
                        zh: '自动选择',
                        en: 'Automatic selection',
                        tw: '自動選擇',
                      ),
                      style: TextStyle(
                        color: p.ink,
                        fontSize: 14,
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                    const SizedBox(height: 3),
                    Text(
                      v3Copy(
                        context,
                        zh: '自动选择可用节点',
                        en: 'Automatically choose an available node',
                        tw: '自動選擇可用節點',
                      ),
                      style: TextStyle(color: p.inkMuted, fontSize: 11),
                    ),
                  ],
                ),
              ),
              if (busy)
                const SizedBox(
                  width: 18,
                  height: 18,
                  child: CircularProgressIndicator(strokeWidth: 2),
                ),
            ],
          ),
        ),
      ),
      ),
    );
  }
}

class V3NodeRow extends StatelessWidget {
  const V3NodeRow({
    super.key,
    required this.node,
    required this.controller,
    required this.onTap,
    required this.busy,
    this.onTest,
    this.testing = false,
  });
  final NodeModel node;
  final AppController controller;
  final VoidCallback? onTap;
  final bool busy;
  final VoidCallback? onTest;
  final bool testing;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final selected =
        !controller.autoSelected && controller.currentNode.id == node.id;
    // The trailing chevron is a touch-platform affordance; desktop rows show
    // no right arrow (selection reads through the row highlight alone).
    final showTrailingChevron =
        defaultTargetPlatform == TargetPlatform.android ||
        defaultTargetPlatform == TargetPlatform.iOS;
    // Screen readers cannot read the selection from the tint alone: the
    // active node announces as selected (mirrors V3NodeRow's own `selected`
    // tint logic on the nodes page).
    return Semantics(
      container: true,
      selected: selected,
      child: AnimatedContainer(
      duration: v3ReducedMotion(context)
          ? Duration.zero
          : V3Motion.fast,
      curve: V3Motion.ease,
      // Selection without a wire-frame: the row melts into a green-tinted
      // surface (the selected node IS the live connection, so success green
      // owns this state), carries a 3dp left indicator bar and a 35% green
      // glow edge instead of a high-contrast full border.
      decoration: BoxDecoration(
        color: selected
            ? Color.alphaBlend(p.success.withValues(alpha: .12), p.surfaceRaised)
            : p.surfaceRaised,
        borderRadius: BorderRadius.circular(V3Radius.card),
        border: Border.all(
          color: selected
              ? p.success.withValues(alpha: .35)
              : Colors.transparent,
        ),
      ),
      // Same shape as the auto row: press ink above the opaque fill, padding
      // inside the pressable so the ink covers the full row rect.
      child: V3Pressable(
        borderRadius: BorderRadius.circular(V3Radius.card),
        hoverTint: p.ink.withValues(alpha: 0.08),
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
          child: Row(
            children: [
              // The 3dp selection indicator bar. Always laid out so the row
              // geometry never jumps when selection changes.
              Container(
                width: 3,
                height: 30,
                margin: const EdgeInsets.only(right: 10),
                decoration: BoxDecoration(
                  color: selected ? p.success : Colors.transparent,
                  borderRadius: BorderRadius.circular(2),
                ),
              ),
              // Same raised tile as the auto row above: the sheet's identity
              // column keeps one spec instead of mixing boxed and bare flags.
              Container(
                width: 38,
                height: 38,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: p.surfaceRaised,
                  borderRadius: BorderRadius.circular(V3Radius.control),
                ),
                child: V3NodeFlag(code: node.code),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    // Fixed 22px name line for every row, tagged or not.
                    // Tags sit centred in the void between the name and the
                    // latency badge — a three-zone row (name left, tags
                    // middle, status right) that keeps the tags in the same
                    // spot on every row instead of trailing the name's
                    // length. The name keeps its natural width but is capped
                    // so the centred tag zone always has room; long names
                    // ellipsize first.
                    SizedBox(
                      height: 22,
                      child: LayoutBuilder(
                        builder: (context, constraints) {
                          final tags = node.tags;
                          // Worst-case tag zone: up to two chips at their
                          // 80px cap plus the 6px gap between them.
                          final tagZone = tags.isEmpty
                              ? 0.0
                              : (tags.length == 1 ? 80.0 : 166.0);
                          // The name never eats into the tag zone: cap it so
                          // the centred tags keep their space plus 8px air.
                          final nameCap = tags.isEmpty
                              ? constraints.maxWidth
                              : math.max(
                                  0.0,
                                  math.min(
                                    constraints.maxWidth * 0.6,
                                    constraints.maxWidth - tagZone - 8,
                                  ),
                                );
                          return Row(
                            children: [
                              ConstrainedBox(
                                constraints: BoxConstraints(maxWidth: nameCap),
                                child: Text(
                                  node.name,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  // Matches the auto row's name voice
                                  // (14/w700); titleMedium's w600 read
                                  // lighter than the row above it inside the
                                  // same sheet.
                                  style: TextStyle(
                                    color: p.ink,
                                    fontSize: 14,
                                    fontWeight: FontWeight.w700,
                                  ),
                                ),
                              ),
                              if (tags.isNotEmpty)
                                Expanded(
                                  child: Center(
                                    child: V3NodeTags(
                                      tags: tags,
                                      maxVisible: 2,
                                      chipMaxWidth: 80,
                                      showOverflow: false,
                                    ),
                                  ),
                                ),
                            ],
                          );
                        },
                      ),
                    ),
                    const SizedBox(height: 3),
                    Text(
                      node.englishName.isNotEmpty
                          ? node.englishName
                          : node.code,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: Theme.of(context).textTheme.bodySmall,
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 8),
              // Consistent desktop / phone affordance: lightning for an
              // untested or timed-out node, milliseconds for a valid result.
              // This is the only per-row latency action; it never switches
              // the selected node when tapped.
              SizedBox(
                width: 70,
                height: 44,
                child: Tooltip(
                  message: v3Copy(context,
                    zh: '测速', en: 'Test latency', tw: '測速'),
                  child: TextButton(
                    key: ValueKey('v3-node-latency-${node.id}'),
                    onPressed: onTest,
                    style: TextButton.styleFrom(
                      minimumSize: const Size(48, 44),
                      padding: EdgeInsets.zero,
                      foregroundColor: p.inkMuted,
                    ),
                    child: AnimatedSwitcher(
                      duration: V3Motion.fast,
                      child: testing
                          ? SizedBox(
                              key: const ValueKey('v3-node-speed-loading'),
                              width: 18,
                              height: 18,
                              child: CircularProgressIndicator(
                                strokeWidth: 2, color: p.lycheeInk))
                          : node.latency <= 0
                              ? Icon(AppIcons.zap,
                                  key: const ValueKey('v3-node-speed-untested'),
                                  size: 20, color: p.inkMuted)
                              : V3LatencyBadge(
                                  key: ValueKey('v3-node-speed-result-${node.id}'),
                                  region: node.region,
                                  latency: node.latency),
                    ),
                  ),
                ),
              ),
              const SizedBox(width: 12),
              // Fixed trailing slot: spinner, chevron or nothing always occupy
              // the same width, so the badge sits at a constant distance from
              // the row edge — rows align, and selection reads through the
              // highlight alone.
              SizedBox(
                width: 20,
                height: 20,
                child: Center(
                  child: busy
                      ? const SizedBox(
                          width: 18,
                          height: 18,
                          child: CircularProgressIndicator(strokeWidth: 2),
                        )
                      : showTrailingChevron
                      ? Icon(
                          AppIcons.chevronRight,
                          color: p.inkMuted,
                          size: 20,
                        )
                      : null,
                ),
              ),
            ],
          ),
        ),
      ),
      ),
    );
  }
}

/// Loading placeholder in the shape of a node row, so the loaded list hands
/// in without the rows snapping in from an empty page (the tickets page's
/// loading-space rule). Shared by the nodes overview and the picker sheet.
class V3NodeSkeletonRow extends StatelessWidget {
  const V3NodeSkeletonRow({super.key});

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: Container(
        height: 62,
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
        decoration: BoxDecoration(
          color: p.surfaceRaised,
          borderRadius: BorderRadius.circular(V3Radius.card),
        ),
        child: const Row(
          children: [
            V3SkeletonBlock(width: 38, height: 38, radius: V3Radius.control),
            SizedBox(width: 12),
            Expanded(
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  FractionallySizedBox(
                    widthFactor: .55,
                    alignment: Alignment.centerLeft,
                    child: V3SkeletonBlock(height: 12),
                  ),
                  SizedBox(height: 7),
                  FractionallySizedBox(
                    widthFactor: .35,
                    alignment: Alignment.centerLeft,
                    child: V3SkeletonBlock(height: 9),
                  ),
                ],
              ),
            ),
            SizedBox(width: 8),
            V3SkeletonBlock(width: 52, height: 20, radius: V3Radius.control),
          ],
        ),
      ),
    );
  }
}
