import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/app_controller.dart';
import '../../shared/models/api_models.dart';
import '../../shared/services/api_client.dart';
import '../../shared/services/panel_api.dart';
import '../theme/v3_motion.dart';
import '../theme/v3_palette.dart';
import '../ui/v3_components.dart';
import '../ui/v3_empty_state.dart';
import '../ui/v3_layout.dart';
import '../ui/v3_mobile_components.dart';
import '../ui/v3_locale_copy.dart';
import '../ui/v3_toast.dart';
import 'v3_ticket_detail_dialog.dart';
import '../../shared/theme/app_icons.dart';

// Loading and loaded rows reserve the same space. Avoid the list shifting
// the page header or its neighboring content when asynchronous data arrives.
const double kV3TicketRowHeight = 76;
const int kV3TicketSkeletonCount = 3;
const double kV3TicketListMinHeight =
    kV3TicketRowHeight * kV3TicketSkeletonCount + kV3TicketSkeletonCount - 1;

class V3TicketsPage extends StatefulWidget {
  const V3TicketsPage({super.key});
  @override
  State<V3TicketsPage> createState() => _V3TicketsPageState();
}

class _V3TicketsPageState extends State<V3TicketsPage> {
  bool _refreshed = false;
  final _search = TextEditingController();

  /// 0 = all levels, 1 = low, 2 = medium, 3 = urgent.
  int _levelFilter = 0;

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  List<TicketModel> get _visibleTickets {
    final query = _search.text.trim().toLowerCase();
    return AppScope.read(context).tickets.where((ticket) {
      final levelOk = _levelFilter == 0 || ticket.level == _levelFilter - 1;
      final queryOk = query.isEmpty ||
          ticket.subject.toLowerCase().contains(query) ||
          '#${ticket.id}'.contains(query);
      return levelOk && queryOk;
    }).toList(growable: false);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_refreshed) return;
    _refreshed = true;
    Future.microtask(AppScope.read(context).refreshTickets);
  }

  Future<void> _openTicket(TicketModel ticket) async {
    final controller = AppScope.read(context);
    await showGeneralDialog<void>(context: context,
      transitionBuilder: v3PopTransition,
      transitionDuration: V3Motion.medium,
      barrierDismissible: true,
      barrierLabel: MaterialLocalizations.of(context).modalBarrierDismissLabel,
      barrierColor: Colors.black.withValues(alpha: .48),
      pageBuilder: (_, _, _) => V3TicketDetailDialog(summary: ticket,
        api: controller.api, onChanged: controller.refreshTickets));
  }

  Future<void> _newTicket() async {
    final controller = AppScope.read(context);
    final created = await showGeneralDialog<bool>(context: context,
      transitionBuilder: v3PopTransition,
      transitionDuration: V3Motion.medium,
      barrierDismissible: true,
      barrierLabel: MaterialLocalizations.of(context).modalBarrierDismissLabel,
      barrierColor: Colors.black.withValues(alpha: .48),
      pageBuilder: (_, _, _) => _NewTicketDialog(api: controller.api));
    if (created == true && mounted) await controller.refreshTickets();
  }

  Widget _phoneTickets(BuildContext context, AppController controller) {
    final p = V3Palette.of(context);
    final tickets = _visibleTickets;
    final error = controller.ticketsError;
    final skeleton = !controller.ticketsLoaded && error == null;
    final levelLabels = [
      v3Copy(context, zh: '全部等级', en: 'All levels', tw: '全部等級'),
      v3Copy(context, zh: '低', en: 'Low', tw: '低'),
      v3Copy(context, zh: '普通', en: 'Medium', tw: '普通'),
      v3Copy(context, zh: '紧急', en: 'Urgent', tw: '緊急'),
    ];
    final scroll = SingleChildScrollView(
      physics: const AlwaysScrollableScrollPhysics(),
      padding: V3MobileDesign.secondaryInsets(context),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        V3PageHeader(
          backPage: AppPage.account,
          title: v3Copy(context, zh: '工单', en: 'Tickets', tw: '工單'),
          subtitle: v3Copy(context,
            zh: '查看和管理支持工单',
            en: 'View and manage support tickets',
            tw: '查看和管理支援工單'),
          trailing: IconButton(
            tooltip: v3Copy(context, zh: '刷新工单',
              en: 'Refresh tickets', tw: '重新整理工單'),
            onPressed: controller.ticketsLoading
                ? null : controller.refreshTickets,
            icon: Icon(AppIcons.refresh, color: p.inkMuted, size: 18)),
        ),
        const SizedBox(height: 16),
        Row(children: [
          Expanded(child: V3MobileSearchField(
            key: const ValueKey('v3-ticket-search'),
            controller: _search,
            hintText: v3Copy(context, zh: '搜索工单主题',
              en: 'Search ticket subject', tw: '搜尋工單主題'),
            onChanged: (_) => setState(() {}),
          )),
          const SizedBox(width: 9),
          PopupMenuButton<int>(
            key: const ValueKey('v3-ticket-level-filter'),
            color: V3MobileDesign.card(context),
            elevation: 8,
            position: PopupMenuPosition.under,
            offset: const Offset(0, 6),
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(V3Radius.field),
              side: BorderSide(color: V3MobileDesign.stroke(context)),
            ),
            onSelected: (value) => setState(() => _levelFilter = value),
            itemBuilder: (context) => [
              for (var i = 0; i < levelLabels.length; i++)
                PopupMenuItem<int>(
                  key: ValueKey('v3-ticket-level-$i'),
                  value: i,
                  child: Row(children: [
                    Expanded(child: Text(levelLabels[i],
                      style: TextStyle(color: p.ink, fontSize: 13))),
                    if (_levelFilter == i)
                      Icon(AppIcons.check, size: 16, color: p.aquaInk),
                  ]),
                ),
            ],
            child: V3MobileFilterPill(
              label: levelLabels[_levelFilter],
            ),
          ),
        ]),
        const SizedBox(height: 10),
        SizedBox(width: double.infinity, height: 48,
          child: FilledButton.icon(
            style: V3MobileDesign.primaryButton(context),
            onPressed: _newTicket,
            icon: const Icon(AppIcons.add, size: 18),
            label: Text(v3Copy(context, zh: '新建工单',
              en: 'New ticket', tw: '新增工單')))),
        const SizedBox(height: 14),
        if (skeleton) const _TicketsSkeleton()
        // Keep already-loaded tickets visible on a failed refresh — cached
        // data beats a blocking error when the server is unreachable. The
        // failure is still named with a retry step right above the list.
        else if (error != null && tickets.isNotEmpty)
          _TicketInlineError(message: error, onRetry: controller.refreshTickets)
        else if (error != null)
          V3EmptyState(
            icon: AppIcons.error,
            title: v3Copy(context, zh: '工单加载失败',
              en: 'Could not load tickets', tw: '工單載入失敗'),
            subtitle: error,
            actionLabel: v3Copy(context, zh: '重试',
              en: 'Retry', tw: '重試'),
            onAction: controller.refreshTickets)
        else if (tickets.isEmpty)
          V3EmptyState(
            icon: AppIcons.headset,
            title: v3Copy(context, zh: '暂无工单',
              en: 'No support tickets', tw: '暫無工單'),
            subtitle: v3Copy(context, zh: '遇到问题时可在这里联系支持。',
              en: 'Contact support when needed.',
              tw: '遇到問題時可在這裡聯絡支援。'),
            actionLabel: v3Copy(context, zh: '创建工单',
              en: 'Create ticket', tw: '建立工單'),
            onAction: _newTicket)
        else
          Column(children: [
            for (var i = 0; i < tickets.length; i++) ...[
              if (i > 0) const SizedBox(height: 12),
              V3MobileCard(
                padding: const EdgeInsets.fromLTRB(16, 15, 16, 14),
                child: _TicketRow(ticket: tickets[i],
                  wide: false, onTap: () => _openTicket(tickets[i])),
              ),
            ],
          ]),
      ]),
    );
    return V3MobileBackdrop(child: scroll);
  }

  @override
  Widget build(BuildContext context) {
    final controller = AppScope.of(context);
    final p = V3Palette.of(context);
    if (defaultTargetPlatform == TargetPlatform.android ||
        defaultTargetPlatform == TargetPlatform.iOS) {
      return _phoneTickets(context, controller);
    }
    final tickets = controller.tickets;
    final openCount = tickets.where((ticket) => ticket.isOpen).length;
    final closedCount = tickets.length - openCount;
    final error = controller.ticketsError;
    final skeleton = !controller.ticketsLoaded && error == null;
    return LayoutBuilder(builder: (context, constraints) {
      final compact = constraints.maxWidth < V3Layout.paneCompact;
      final createLabel = v3Copy(context, zh: '新建工单',
        en: 'New ticket', tw: '新增工單');
      return SingleChildScrollView(
        physics: const AlwaysScrollableScrollPhysics(),
        padding: V3Layout.pageInsets,
        child: V3WaveColumn(crossAxisAlignment: CrossAxisAlignment.start, children: [
          // No header height reserve: V3PageHeader bottoms-align its row, so
          // a minHeight box here pushed the heading 35dp below every other
          // page's first line.
          V3PageHeader(
              backPage: AppPage.account,
            title: v3Copy(context, zh: '工单',
              en: 'Tickets', tw: '工單'),
            subtitle: v3Copy(context,
              zh: '平均响应 < 2 小时',
              en: 'Average response < 2 hours',
              tw: '平均回應 < 2 小時'),
            trailing: Row(mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.end, children: [
                if (!compact)
                  FilledButton.icon(onPressed: _newTicket,
                    icon: const Icon(AppIcons.add), label: Text(createLabel)),
                IconButton(tooltip: v3Copy(context, zh: '刷新工单',
                    en: 'Refresh tickets', tw: '重新整理工單'),
                  onPressed: controller.ticketsLoading
                    ? null : controller.refreshTickets,
                  icon: const Icon(AppIcons.refresh)),
              ])),
          if (compact) ...[
            const SizedBox(height: 16),
            SizedBox(width: double.infinity,
              child: FilledButton.icon(onPressed: _newTicket,
                icon: const Icon(AppIcons.add), label: Text(createLabel))),
          ],
          const SizedBox(height: 18),
          Row(children: [
            Expanded(child: V3MetricTile(label: v3Copy(context,
                zh: '全部工单', en: 'All tickets', tw: '全部工單'),
              value: '${tickets.length}', accent: p.lychee, loading: skeleton)),
            const SizedBox(width: 12),
            Expanded(child: V3MetricTile(label: v3Copy(context,
                zh: '处理中', en: 'Open', tw: '處理中'),
              value: '$openCount', accent: p.warning, loading: skeleton)),
            const SizedBox(width: 12),
            Expanded(child: V3MetricTile(label: v3Copy(context,
                zh: '已关闭', en: 'Closed', tw: '已關閉'),
              value: '$closedCount', accent: p.success, loading: skeleton)),
          ]),
          const SizedBox(height: 16),
          // Stacked long cards (Elegant reference): each ticket is its own
          // rounded surface, mirroring the orders list anatomy.
          if (skeleton)
            const _TicketsSkeleton()
          else if (error != null && tickets.isNotEmpty)
            _TicketInlineError(message: error, onRetry: controller.refreshTickets)
          else if (error != null)
            _TicketStateCard(child: V3EmptyState(icon: AppIcons.error,
              title: v3Copy(context, zh: '工单加载失败',
                en: 'Could not load tickets', tw: '工單載入失敗'),
              subtitle: error,
              actionLabel: v3Copy(context, zh: '重试', en: 'Retry', tw: '重試'),
              onAction: controller.refreshTickets))
          else if (tickets.isEmpty)
            _TicketStateCard(child: V3EmptyState(icon: AppIcons.headset,
              title: v3Copy(context, zh: '还没有工单',
                en: 'No tickets yet', tw: '尚無工單'),
              subtitle: v3Copy(context,
                zh: '遇到问题时，可以直接从这里联系支持。',
                en: 'Contact support here whenever you need help.',
                tw: '遇到問題時，可直接在此聯絡支援。'),
              actionLabel: v3Copy(context, zh: '创建第一张工单',
                en: 'Create your first ticket', tw: '建立第一張工單'),
              onAction: _newTicket))
          else
            for (var i = 0; i < tickets.length; i++) ...[
              if (i > 0) const SizedBox(height: 12),
              Container(width: double.infinity, padding: const EdgeInsets.all(18),
                decoration: BoxDecoration(color: p.surface,
                  borderRadius: BorderRadius.circular(V3Radius.card),
                  boxShadow: p.shadows),
                child: _TicketRow(ticket: tickets[i],
                  wide: constraints.maxWidth >= V3Layout.paneCompact,
                  onTap: () => _openTicket(tickets[i]))),
            ],
        ]),
      );
    });
  }
}

/// A quiet failure banner for a refresh that failed while cached tickets are
/// still on screen: names the error, keeps the list, offers one retry step.
class _TicketInlineError extends StatelessWidget {
  const _TicketInlineError({required this.message, required this.onRetry});
  final String message;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Container(
      margin: const EdgeInsets.only(bottom: 10),
      padding: const EdgeInsets.fromLTRB(12, 9, 6, 9),
      decoration: BoxDecoration(
        color: p.danger.withValues(alpha: .08),
        borderRadius: BorderRadius.circular(V3Radius.field),
        border: Border.all(color: p.danger.withValues(alpha: .28)),
      ),
      child: Row(children: [
        Icon(AppIcons.error, size: 15, color: p.dangerInk),
        const SizedBox(width: 8),
        Expanded(child: Text(message, maxLines: 2,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: p.inkMuted, fontSize: 12, height: 1.3))),
        TextButton(
          onPressed: onRetry,
          style: TextButton.styleFrom(
            visualDensity: VisualDensity.compact,
            foregroundColor: p.dangerInk,
            textStyle: V3MobileDesign.buttonLabel(context, fontSize: 12)),
          child: Text(v3Copy(context, zh: '重试', en: 'Retry', tw: '重試')),
        ),
      ]),
    );
  }
}

/// One rounded surface for the list's empty / error states.
class _TicketStateCard extends StatelessWidget {
  const _TicketStateCard({required this.child});
  final Widget child;
  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Container(width: double.infinity, padding: const EdgeInsets.all(18),
      constraints: const BoxConstraints(minHeight: kV3TicketListMinHeight),
      decoration: BoxDecoration(color: p.surface,
        borderRadius: BorderRadius.circular(V3Radius.card),
        boxShadow: p.shadows),
      child: child);
  }
}

class _TicketsSkeleton extends StatelessWidget {
  const _TicketsSkeleton();
  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Column(children: [
      for (var i = 0; i < kV3TicketSkeletonCount; i++) ...[
        if (i > 0) const SizedBox(height: 12),
        Container(width: double.infinity, padding: const EdgeInsets.all(18),
          decoration: BoxDecoration(color: p.surface,
            borderRadius: BorderRadius.circular(V3Radius.card),
            boxShadow: p.shadows),
          child: const _TicketSkeletonRow()),
      ],
    ]);
  }
}

class _TicketSkeletonRow extends StatelessWidget {
  const _TicketSkeletonRow();
  @override
  Widget build(BuildContext context) {
    return const Padding(padding: EdgeInsets.zero,
      child: Row(children: [
        V3SkeletonBlock(width: 44, height: 44, radius: V3Radius.field),
        SizedBox(width: 13),
        Expanded(child: Column(mainAxisAlignment: MainAxisAlignment.center,
          crossAxisAlignment: CrossAxisAlignment.start, children: [
            FractionallySizedBox(widthFactor: .72,
              alignment: Alignment.centerLeft,
              child: V3SkeletonBlock(height: 12)),
            SizedBox(height: 7),
            FractionallySizedBox(widthFactor: .45,
              alignment: Alignment.centerLeft,
              child: V3SkeletonBlock(height: 9)),
          ])),
        SizedBox(width: 12),
        V3SkeletonBlock(width: 44, height: 20, radius: V3Radius.control),
      ]));
  }
}

class _TicketRow extends StatelessWidget {
  const _TicketRow({required this.ticket, required this.wide,
    required this.onTap});
  final TicketModel ticket;
  final bool wide;
  final VoidCallback onTap;
  /// The status chip. Open tickets lead with the amber clock — shape codes
  /// the state before colour does; closed tickets keep the plain text mark.
  Widget _status(BuildContext context, TicketModel ticket, Color statusColor) {
    final label = v3Copy(context, zh: ticket.statusLabel,
      en: ticket.isOpen ? 'Open' : 'Closed',
      tw: ticket.isOpen ? '處理中' : '已關閉');
    return Row(mainAxisSize: MainAxisSize.min, children: [
      if (ticket.isOpen) ...[
        Icon(AppIcons.clock, size: 12, color: statusColor),
        const SizedBox(width: 4),
      ],
      Flexible(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis,
        style: TextStyle(color: statusColor, fontSize: 11,
          fontWeight: FontWeight.w800))),
    ]);
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final statusColor = ticket.isOpen ? p.warningInk : p.successInk;
    // The level tag renders at 10px, so it needs text-safe inks; low priority
    // is deliberately de-emphasised rather than given an accent color — aqua
    // is a decorative fill tone and drops to ~1.6:1 as text on light surfaces.
    final levelColor = switch (ticket.level) {
      2 => p.dangerInk, 1 => p.warningInk, _ => p.inkMuted,
    };
    final levelLabel = switch (ticket.level) {
      2 => v3Copy(context, zh: ticket.levelLabel,
        en: 'Urgent', tw: '緊急'),
      1 => v3Copy(context, zh: ticket.levelLabel,
        en: 'Medium', tw: '中等'),
      _ => v3Copy(context, zh: ticket.levelLabel,
        en: 'Low', tw: '低'),
    };
    if (!wide) {
      final statusTone = ticket.isOpen
          ? V3ChipTone.info : V3ChipTone.danger;
      final levelTone = switch (ticket.level) {
        2 => V3ChipTone.danger,
        1 => V3ChipTone.warning,
        _ => V3ChipTone.neutral,
      };
      return V3Pressable(
        borderRadius: BorderRadius.circular(V3Radius.card), onTap: onTap,
        hoverTint: p.ink.withValues(alpha: 0.045),
        child: Padding(
          padding: EdgeInsets.zero,
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Expanded(child: Text(ticket.subject.trim().isEmpty
                    ? v3Copy(context, zh: '未命名工单', en: 'Untitled ticket',
                      tw: '未命名工單') : ticket.subject,
                  maxLines: 2, overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: p.ink, fontSize: 15,
                    fontWeight: FontWeight.w700))),
                const SizedBox(width: 8),
                Icon(AppIcons.externalLink, size: 16,
                  color: p.inkMuted.withValues(alpha: .7)),
              ]),
              const SizedBox(height: 7),
              Text(ticket.dateDisplay,
                style: TextStyle(color: p.inkMuted, fontSize: 11,
                  fontFeatures: const [FontFeature.tabularFigures()])),
              const SizedBox(height: 12),
              Wrap(spacing: 8, runSpacing: 8, children: [
                V3MobileStatusChip(
                  label: v3Copy(context, zh: ticket.statusLabel,
                    en: ticket.isOpen ? 'Open' : 'Closed',
                    tw: ticket.isOpen ? '處理中' : '已關閉'),
                  tone: statusTone,
                  icon: ticket.isOpen ? AppIcons.checkCircle : AppIcons.close,
                ),
                V3MobileStatusChip(
                  label: levelLabel,
                  tone: levelTone,
                  icon: AppIcons.info,
                ),
              ]),
            ],
          ),
        ),
      );
    }
    return V3Pressable(borderRadius: BorderRadius.circular(V3Radius.card), onTap: onTap,
      hoverTint: p.ink.withValues(alpha: 0.08),
      child: Padding(padding: EdgeInsets.zero,
          child: Row(children: [
            Container(width: 44, height: 44,
              decoration: BoxDecoration(color: statusColor.withValues(alpha: .1),
                borderRadius: BorderRadius.circular(V3Radius.field)),
              child: Icon(AppIcons.support, color: statusColor, size: 20)),
            const SizedBox(width: 13),
            Expanded(child: Column(mainAxisAlignment: MainAxisAlignment.center,
              crossAxisAlignment: CrossAxisAlignment.start, children: [
                Text(ticket.subject.trim().isEmpty
                    ? v3Copy(context, zh: '未命名工单',
                        en: 'Untitled ticket', tw: '未命名工單')
                    : ticket.subject, maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: p.ink, fontSize: 12,
                    fontWeight: FontWeight.w800)),
                const SizedBox(height: 4),
                Text('#${ticket.id} · ${ticket.dateDisplay}', maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: p.inkMuted, fontSize: 11,
                    fontFeatures: const [FontFeature.tabularFigures()])),
              ])),
            const SizedBox(width: 12),
            Container(padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 6),
              decoration: BoxDecoration(color: levelColor.withValues(alpha: .1),
                borderRadius: BorderRadius.circular(V3Radius.control)),
              child: Text(levelLabel, style: TextStyle(color: levelColor,
                fontSize: 11, fontWeight: FontWeight.w800))),
            const SizedBox(width: 9),
            _status(context, ticket, statusColor),
            const SizedBox(width: 5),
            Icon(AppIcons.chevronRight, color: p.inkMuted, size: 18),
          ])));
  }
}

class _NewTicketDialog extends StatefulWidget {
  const _NewTicketDialog({required this.api});
  final PanelApi api;
  @override
  State<_NewTicketDialog> createState() => _NewTicketDialogState();
}

class _NewTicketDialogState extends State<_NewTicketDialog> {
  final _subject = TextEditingController();
  final _messageController = TextEditingController();
  int _level = 1;
  bool _submitting = false;
  String? _error;

  @override
  void dispose() {
    _subject.dispose(); _messageController.dispose(); super.dispose();
  }

  Future<void> _submit() async {
    final subject = _subject.text.trim();
    final message = _messageController.text.trim();
    if (subject.isEmpty || message.isEmpty) {
      setState(() => _error = v3Copy(context,
        zh: '请填写主题和问题描述',
        en: 'Enter a subject and describe your issue',
        tw: '請填寫主題及問題描述'));
      return;
    }
    if (_submitting) return;
    // Captured before the await so the failure toast outlives the dialog.
    final overlay = Overlay.of(context, rootOverlay: true);
    setState(() { _submitting = true; _error = null; });
    try {
      await widget.api.createTicket(subject: subject,
        level: _level, message: message);
      if (mounted) Navigator.of(context).pop(true);
    } catch (error) {
      if (!mounted) return;
      // An unconfigured API base is a dev-review state, not user-facing
      // feedback: close quietly instead of showing the raw config string.
      if (error is ApiNotConfiguredException) {
        Navigator.of(context).pop(false);
        return;
      }
      // Async result errors are transient toasts; only field validation
      // stays inline (M3).
      V3Toast.showInOverlay(overlay, v3UserFacingError(context, error),
        type: V3ToastType.error);
      setState(() => _submitting = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return AlertDialog(backgroundColor: p.surface,
      title: Text(v3Copy(context, zh: '新建工单',
        en: 'New ticket', tw: '新增工單')),
      content: SizedBox(width: 520,
        child: SingleChildScrollView(
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            TextField(controller: _subject, autofocus: true,
              textInputAction: TextInputAction.next,
              decoration: InputDecoration(labelText: v3Copy(context,
                zh: '主题', en: 'Subject', tw: '主題'))),
            const SizedBox(height: 16),
            Text(v3Copy(context, zh: '优先级',
              en: 'Priority', tw: '優先級'),
              style: TextStyle(color: p.inkMuted, fontSize: 11)),
            const SizedBox(height: 8),
            SegmentedButton<int>(segments: [
              ButtonSegment(value: 0, label: Text(v3Copy(context,
                zh: '低', en: 'Low', tw: '低'))),
              ButtonSegment(value: 1, label: Text(v3Copy(context,
                zh: '中等', en: 'Medium', tw: '中等'))),
              ButtonSegment(value: 2, label: Text(v3Copy(context,
                zh: '紧急', en: 'Urgent', tw: '緊急'))),
            ], selected: {_level}, showSelectedIcon: false,
              onSelectionChanged: (value) => setState(() => _level = value.first)),
            const SizedBox(height: 16),
            TextField(controller: _messageController,
              minLines: 5, maxLines: 8,
              decoration: InputDecoration(labelText: v3Copy(context,
                zh: '问题描述', en: 'Issue description', tw: '問題描述'),
                alignLabelWithHint: true)),
            if (_error != null) ...[
              const SizedBox(height: 12),
              Text(_error!, style: TextStyle(color: p.dangerInk, fontSize: 11)),
            ],
          ]))),
      actions: [
        TextButton(onPressed: _submitting ? null
          : () => Navigator.of(context).pop(false),
          child: Text(v3Copy(context, zh: '取消', en: 'Cancel', tw: '取消'))),
        FilledButton(onPressed: _submitting ? null : _submit,
          child: _submitting
            ? SizedBox(width: 16, height: 16,
                child: CircularProgressIndicator(strokeWidth: 2,
                  color: p.onLychee))
            : Text(v3Copy(context, zh: '提交工单',
                en: 'Submit ticket', tw: '提交工單'))),
      ]);
  }
}

