import 'package:material_ui/material_ui.dart';

import '../../app/app_controller.dart';
import '../commerce/v3_payment_flow.dart';
import '../theme/v3_motion.dart';
import '../theme/v3_palette.dart';
import '../ui/v3_components.dart';
import '../ui/v3_dropdown.dart';
import '../ui/v3_layout.dart';
import '../ui/v3_locale_copy.dart';
import '../ui/v3_mobile_components.dart';
import '../ui/v3_sheet.dart';
import '../ui/v3_toast.dart';
import '../../shared/theme/app_icons.dart';

/// Wallet actions retain independent dialogs, rather than a nested funds hub.
Future<void> showV3RechargeDialog(BuildContext context) {
  return showGeneralDialog<void>(context: context,
    transitionBuilder: v3PopTransition,
    transitionDuration: V3Motion.medium,
    barrierDismissible: true,
    barrierLabel: MaterialLocalizations.of(context).modalBarrierDismissLabel,
    barrierColor: Colors.black.withValues(alpha: .48),
    pageBuilder: (_, _, _) => _RechargeDialog(
      onViewOrders: () => openV3Page(context, AppPage.orders)));
}

/// [setBusy] marks the caller's wallet panel busy across the API await —
/// the window after every dialog has closed, when the entry buttons are
/// reachable again. The dialog phase is user input, not a pending money
/// movement, and a dialog gates its own screen behind a modal barrier.
///
/// Deprecated (round-3 N02): panels now spin their entry buttons from the
/// controller's walletBusy flag instead. The callback stays only until the
/// remaining call sites stop passing it — do not add new callers.
Future<void> showV3TransferDialog(BuildContext context,
    {void Function(bool busy)? setBusy}) async {
  final controller = AppScope.read(context);
  if (controller.withdrawable <= 0) {
    _toast(context, v3Copy(context, zh: '当前没有可转入余额的佣金',
      en: 'No commission available to transfer',
      tw: '目前沒有可轉入餘額的佣金'));
    return;
  }
  final success = v3Copy(context, zh: '佣金已转入余额',
    en: 'Commission transferred to balance', tw: '佣金已轉入餘額');
  final amount = await showGeneralDialog<double>(context: context,
    transitionBuilder: v3PopTransition,
    transitionDuration: V3Motion.medium,
    barrierDismissible: true,
    barrierLabel: MaterialLocalizations.of(context).modalBarrierDismissLabel,
    barrierColor: Colors.black.withValues(alpha: .48),
    pageBuilder: (_, _, _) => _AmountDialog(
      title: v3Copy(context, zh: '佣金转余额',
        en: 'Transfer commission', tw: '佣金轉餘額'),
      subtitle: v3Copy(context,
        zh: '可用 ${controller.currencySymbol}${controller.withdrawable.toStringAsFixed(2)}',
        en: 'Available ${controller.currencySymbol}${controller.withdrawable.toStringAsFixed(2)}',
        tw: '可用 ${controller.currencySymbol}${controller.withdrawable.toStringAsFixed(2)}'),
      maximum: controller.withdrawable,
      currencySymbol: controller.currencySymbol));
  if (amount == null || !context.mounted) return;
  // Money moves the moment the API call lands, so re-confirm the exact
  // amount after the form closes — same guard as cancelling an order.
  final confirmed = await showV3ConfirmDialog(context,
    title: v3Copy(context, zh: '确认转入余额',
      en: 'Transfer to balance?', tw: '確認轉入餘額'),
    body: v3Copy(context,
      zh: '将把 ${controller.currencySymbol}${amount.toStringAsFixed(2)} 佣金转入账户余额。',
      en: '${controller.currencySymbol}${amount.toStringAsFixed(2)} of commission will be moved to your account balance.',
      tw: '將把 ${controller.currencySymbol}${amount.toStringAsFixed(2)} 佣金轉入帳戶餘額。'),
    confirmLabel: v3Copy(context, zh: '确认转入',
      en: 'Transfer', tw: '確認轉入'));
  if (!confirmed || !context.mounted) return;
  setBusy?.call(true);
  try {
    final error = await controller.transferCommissionToBalance(amount);
    if (!context.mounted) return;
    _toast(context, error ?? success,
      type: error == null ? V3ToastType.success : V3ToastType.error);
  } finally {
    setBusy?.call(false);
  }
}

/// [setBusy] mirrors [showV3TransferDialog]: the panel spins its entry only
/// across the API await, never across the dialogs. Deprecated the same way —
/// prefer the controller's walletBusy flag (round-3 N02).
Future<void> showV3WithdrawDialog(BuildContext context,
    {void Function(bool busy)? setBusy}) async {
  final controller = AppScope.read(context);
  if (!controller.withdrawEnabled) {
    _toast(context, v3Copy(context, zh: '当前账户暂未开放佣金提现',
      en: 'Withdrawals are not available for this account',
      tw: '目前帳戶尚未開放佣金提領'));
    return;
  }
  if (controller.withdrawable <= 0) {
    _toast(context, v3Copy(context, zh: '当前没有可提现佣金',
      en: 'No commission available to withdraw',
      tw: '目前沒有可提領佣金'));
    return;
  }
  final success = v3Copy(context, zh: '提现申请已提交',
    en: 'Withdrawal request submitted', tw: '提領申請已提交');
  final result = await showGeneralDialog<_WithdrawRequest>(context: context,
    transitionBuilder: v3PopTransition,
    transitionDuration: V3Motion.medium,
    barrierDismissible: true,
    barrierLabel: MaterialLocalizations.of(context).modalBarrierDismissLabel,
    barrierColor: Colors.black.withValues(alpha: .48),
    pageBuilder: (_, _, _) => _WithdrawDialog(
      maximum: controller.withdrawable,
      minimum: controller.minWithdrawAmount,
      methods: controller.withdrawMethods,
      currencySymbol: controller.currencySymbol));
  if (result == null || !context.mounted) return;
  // A withdrawal request names a payout destination, so the confirmation
  // restates amount, method and account for one final check.
  final confirmed = await showV3ConfirmDialog(context,
    title: v3Copy(context, zh: '确认提现申请',
      en: 'Confirm withdrawal?', tw: '確認提領申請'),
    body: v3Copy(context,
      zh: '将申请提现 ${controller.currencySymbol}${result.amount.toStringAsFixed(2)} 至${result.method}账号 ${result.account}。',
      en: 'This will submit a withdrawal of ${controller.currencySymbol}${result.amount.toStringAsFixed(2)} to your ${result.method} account ${result.account}.',
      tw: '將申請提領 ${controller.currencySymbol}${result.amount.toStringAsFixed(2)} 至${result.method}帳號 ${result.account}。'),
    confirmLabel: v3Copy(context, zh: '提交提现',
      en: 'Submit withdrawal', tw: '提交提領'));
  if (!confirmed || !context.mounted) return;
  setBusy?.call(true);
  try {
    final error = await controller.withdrawCommission(
      amount: result.amount, account: result.account, method: result.method);
    if (!context.mounted) return;
    _toast(context, error ?? success,
      type: error == null ? V3ToastType.success : V3ToastType.error);
  } finally {
    setBusy?.call(false);
  }
}

void _toast(BuildContext context, String message,
    {V3ToastType type = V3ToastType.info}) {
  V3Toast.show(context, message, type: type);
}

class _RechargeDialog extends StatefulWidget {
  const _RechargeDialog({required this.onViewOrders});
  final VoidCallback onViewOrders;
  @override
  State<_RechargeDialog> createState() => _RechargeDialogState();
}

class _RechargeDialogState extends State<_RechargeDialog> {
  static const _presets = <double>[10, 30, 50, 100, 200, 500];
  final _amountController = TextEditingController(text: '100');
  bool _busy = false;
  String? _error;

  @override
  void dispose() { _amountController.dispose(); super.dispose(); }

  Future<void> _submit() async {
    if (_busy) return;
    final controller = AppScope.read(context);
    final amount = double.tryParse(_amountController.text.trim()) ?? 0;
    if (amount <= 0) {
      setState(() => _error = v3Copy(context, zh: '请输入有效充值金额',
        en: 'Enter a valid top-up amount', tw: '請輸入有效儲值金額'));
      return;
    }
    // Captured before the await so the failure toast outlives the dialog.
    final overlay = Overlay.of(context, rootOverlay: true);
    setState(() { _busy = true; _error = null; });
    try {
      final tradeNo = await controller.api.submitRechargeOrder((amount * 100).round());
      if (!mounted) return;
      final paid = await showV3PaymentFlow(context: context, tradeNo: tradeNo,
        fallbackAmount: amount, currencySymbol: controller.currencySymbol,
        api: controller.api, onPaid: controller.refreshData,
        onViewOrders: () {
          Navigator.of(context).pop();
          widget.onViewOrders();
        });
      if (!mounted) return;
      // A settled payment already refreshed the wallet through onPaid above;
      // running the same full refresh again here fires every wallet endpoint
      // twice back to back (round-3 F24). Only an abandoned flow — the user
      // closed the payment panel without paying — still needs the catch-up.
      if (!paid) await controller.refreshData();
      if (mounted && paid) {
        // The order is settled; close the recharge dialog so a second
        // submission cannot create a duplicate order.
        Navigator.of(context).pop();
      }
    } catch (error) {
      // Async result errors are transient toasts; only field validation
      // stays inline (M3). v3UserFacingError resolves l10n through a live
      // context, and every throw path here (the order submission; refresh
      // is swallow-all now) happens while the dialog is still mounted.
      if (mounted) {
        V3Toast.showInOverlay(overlay, v3UserFacingError(context, error),
          type: V3ToastType.error);
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final symbol = AppScope.of(context).currencySymbol;
    // While the order/payment is in flight the dialog is not dismissible: a
    // silent close (barrier tap, ESC) would orphan the created order.
    // PopScope covers the barrier and ESC; the close button is disabled for
    // the same window below, and the success-path pops are direct
    // Navigator.pop calls, which bypass PopScope by design.
    return PopScope(canPop: !_busy, child: Dialog(backgroundColor: Colors.transparent,
      insetPadding: const EdgeInsets.all(24),
      child: Container(width: 420,
        constraints: BoxConstraints(
          maxHeight: MediaQuery.sizeOf(context).height * 0.85),
        padding: const EdgeInsets.all(V3Layout.dialogPadding),
        decoration: BoxDecoration(color: p.surface,
          borderRadius: BorderRadius.circular(V3Radius.panel)),
        child: SingleChildScrollView(child: Column(mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start, children: [
            Row(children: [
              Expanded(child: Text(v3Copy(context, zh: '充值余额',
                en: 'Top up balance', tw: '儲值餘額'),
                style: Theme.of(context).textTheme.headlineMedium)),
              IconButton(tooltip: v3Copy(context, zh: '关闭',
                  en: 'Close', tw: '關閉'),
                // Busy-window parity with PopScope: a disabled close is the
                // visible half of the not-dismissible contract.
                onPressed: _busy ? null : () => Navigator.of(context).pop(),
                icon: const Icon(AppIcons.close)),
            ]),
            const SizedBox(height: 6),
            TextField(controller: _amountController, autofocus: true,
              keyboardType: const TextInputType.numberWithOptions(decimal: true),
              onSubmitted: (_) => _submit(),
              decoration: InputDecoration(prefixText: '$symbol ', hintText: '100',
                filled: true, fillColor: p.surfaceRaised,
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(V3Radius.field),
                  borderSide: BorderSide.none))),
            const SizedBox(height: 12),
            Wrap(spacing: 8, runSpacing: 8, children: [
              for (final amount in _presets)
                ActionChip(label: Text('$symbol${amount.toStringAsFixed(0)}'),
                  onPressed: _busy ? null : () => setState(() =>
                    _amountController.text = amount.toStringAsFixed(0))),
            ]),
            if (_error != null) ...[
              const SizedBox(height: 12),
              Text(_error!, style: TextStyle(color: p.dangerInk, fontSize: 11)),
            ],
            const SizedBox(height: 18),
            SizedBox(width: double.infinity, height: 48,
              child: FilledButton.icon(onPressed: _busy ? null : _submit,
                style: FilledButton.styleFrom(backgroundColor: p.lychee,
                  foregroundColor: p.onLychee,
                  shape: RoundedRectangleBorder(
                    borderRadius: BorderRadius.circular(V3Radius.field))),
                // The spinner rides the 18px icon slot, so the button keeps
                // its geometry while the order is in flight (M3).
                icon: _busy
                    ? SizedBox(width: 18, height: 18,
                        child: CircularProgressIndicator(strokeWidth: 2,
                          color: p.onLychee))
                    : const Icon(AppIcons.card, size: 18),
                label: Text(v3Copy(context, zh: '去支付',
                  en: 'Continue to payment', tw: '前往付款')))),
          ])))));
  }
}

class _AmountDialog extends StatefulWidget {
  const _AmountDialog({required this.title, required this.subtitle,
    required this.maximum, required this.currencySymbol});
  final String title;
  final String subtitle;
  final double maximum;
  final String currencySymbol;
  @override
  State<_AmountDialog> createState() => _AmountDialogState();
}

class _AmountDialogState extends State<_AmountDialog> {
  final _controller = TextEditingController();
  String? _error;
  @override
  void dispose() { _controller.dispose(); super.dispose(); }

  void _submit() {
    final amount = double.tryParse(_controller.text.trim()) ?? 0;
    if (amount <= 0 || amount > widget.maximum) {
      setState(() => _error = v3Copy(context,
        zh: '请输入 0 到 ${widget.maximum.toStringAsFixed(2)} 之间的金额',
        en: 'Enter an amount between 0 and ${widget.maximum.toStringAsFixed(2)}',
        tw: '請輸入 0 到 ${widget.maximum.toStringAsFixed(2)} 之間的金額'));
      return;
    }
    Navigator.of(context).pop(amount);
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Dialog(backgroundColor: Colors.transparent,
      child: Container(width: 400,
        constraints: BoxConstraints(
          maxHeight: MediaQuery.sizeOf(context).height * 0.85),
        padding: const EdgeInsets.all(V3Layout.dialogPadding),
        decoration: BoxDecoration(color: p.surface,
          borderRadius: BorderRadius.circular(V3Radius.panel)),
        child: SingleChildScrollView(child: Column(mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start, children: [
            Row(children: [
              Expanded(child: Text(widget.title,
                style: Theme.of(context).textTheme.headlineMedium)),
              IconButton(tooltip: v3Copy(context, zh: '关闭',
                  en: 'Close', tw: '關閉'),
                onPressed: () => Navigator.of(context).pop(),
                icon: const Icon(AppIcons.close)),
            ]),
            const SizedBox(height: 6),
            Text(widget.subtitle,
              style: TextStyle(color: p.inkMuted, fontSize: 11,
                fontFeatures: const [FontFeature.tabularFigures()])),
            const SizedBox(height: 18),
            TextField(controller: _controller, autofocus: true,
              keyboardType: const TextInputType.numberWithOptions(decimal: true),
              onSubmitted: (_) => _submit(),
              decoration: InputDecoration(prefixText: '${widget.currencySymbol} ',
                suffixIcon: _AllAmountButton(onTap: () =>
                  _controller.text = widget.maximum.toStringAsFixed(2)),
                filled: true, fillColor: p.surfaceRaised,
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(V3Radius.field),
                  borderSide: BorderSide.none))),
            if (_error != null) ...[
              const SizedBox(height: 10),
              Text(_error!, style: TextStyle(color: p.dangerInk, fontSize: 11)),
            ],
            const SizedBox(height: 18),
            SizedBox(width: double.infinity, height: 46,
              child: FilledButton(onPressed: _submit,
                child: Text(v3Copy(context, zh: '确认转入',
                  en: 'Confirm transfer', tw: '確認轉入')))),
          ]))));
  }
}

class _WithdrawDialog extends StatefulWidget {
  const _WithdrawDialog({required this.maximum, required this.minimum,
    required this.methods, required this.currencySymbol});
  final double maximum;
  final double minimum;
  final List<String> methods;
  final String currencySymbol;
  @override
  State<_WithdrawDialog> createState() => _WithdrawDialogState();
}

class _WithdrawDialogState extends State<_WithdrawDialog> {
  final _amountController = TextEditingController();
  final _accountController = TextEditingController();
  String? _method;
  String? _error;
  @override
  void initState() {
    super.initState();
    if (widget.methods.isNotEmpty) _method = widget.methods.first;
  }
  @override
  void dispose() {
    _amountController.dispose(); _accountController.dispose(); super.dispose();
  }

  void _submit() {
    final amount = double.tryParse(_amountController.text.trim()) ?? 0;
    final account = _accountController.text.trim();
    final method = _method?.trim() ?? '';
    final min = widget.minimum > 0 ? widget.minimum : 0;
    if (amount <= 0 || amount > widget.maximum || amount < min) {
      setState(() => _error = min > 0
        ? v3Copy(context,
            zh: '金额需在 ${widget.currencySymbol}${min.toStringAsFixed(2)} 到 ${widget.currencySymbol}${widget.maximum.toStringAsFixed(2)} 之间',
            en: 'Amount must be ${widget.currencySymbol}${min.toStringAsFixed(2)} to ${widget.currencySymbol}${widget.maximum.toStringAsFixed(2)}',
            tw: '金額需在 ${widget.currencySymbol}${min.toStringAsFixed(2)} 到 ${widget.currencySymbol}${widget.maximum.toStringAsFixed(2)} 之間')
        : v3Copy(context, zh: '请输入有效提现金额',
            en: 'Enter a valid withdrawal amount', tw: '請輸入有效提領金額'));
      return;
    }
    if (account.isEmpty || method.isEmpty) {
      setState(() => _error = v3Copy(context, zh: '请选择提现方式并填写收款账号',
        en: 'Choose a method and enter a payout account',
        tw: '請選擇提領方式並填寫收款帳號'));
      return;
    }
    Navigator.of(context).pop(_WithdrawRequest(
      amount: amount, account: account, method: method));
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Dialog(backgroundColor: Colors.transparent,
      child: Container(width: 430,
        constraints: BoxConstraints(
          maxHeight: MediaQuery.sizeOf(context).height * 0.85),
        padding: const EdgeInsets.all(V3Layout.dialogPadding),
        decoration: BoxDecoration(color: p.surface,
          borderRadius: BorderRadius.circular(V3Radius.panel)),
        child: SingleChildScrollView(child: Column(mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start, children: [
            Row(children: [
              Expanded(child: Text(v3Copy(context, zh: '申请提现',
                en: 'Request withdrawal', tw: '申請提領'),
                style: Theme.of(context).textTheme.headlineMedium)),
              IconButton(tooltip: v3Copy(context, zh: '关闭',
                  en: 'Close', tw: '關閉'),
                onPressed: () => Navigator.of(context).pop(),
                icon: const Icon(AppIcons.close)),
            ]),
            const SizedBox(height: 18),
            Text(v3Copy(context, zh: '提现方式',
                en: 'WITHDRAWAL METHOD', tw: '提領方式'),
              style: TextStyle(color: p.inkMuted, fontSize: 11,
                fontWeight: FontWeight.w800, letterSpacing: 1.5)),
            const SizedBox(height: 8),
            V3Dropdown<String>(
              value: _method ?? '',
              items: widget.methods,
              label: (method) => method,
              onChanged: (value) => setState(() => _method = value),
              width: double.infinity),
            const SizedBox(height: 12),
            // Autofocus lands on the first text input (round-3 F26): the
            // keyboard opens on the account field instead of the amount at
            // the bottom, and Tab/Enter walk forward to amount and submit.
            TextField(controller: _accountController, autofocus: true,
              textInputAction: TextInputAction.next,
              decoration: InputDecoration(labelText: v3Copy(context,
                zh: '收款账号', en: 'Payout account', tw: '收款帳號'))),
            const SizedBox(height: 12),
            TextField(controller: _amountController,
              keyboardType: const TextInputType.numberWithOptions(decimal: true),
              onSubmitted: (_) => _submit(),
              decoration: InputDecoration(labelText: v3Copy(context,
                  zh: '提现金额', en: 'Withdrawal amount', tw: '提領金額'),
                prefixText: '${widget.currencySymbol} ',
                suffixIcon: _AllAmountButton(onTap: () =>
                  _amountController.text = widget.maximum.toStringAsFixed(2)))),
            if (_error != null) ...[
              const SizedBox(height: 10),
              Text(_error!, style: TextStyle(color: p.dangerInk, fontSize: 11)),
            ],
            const SizedBox(height: 18),
            SizedBox(width: double.infinity, height: 46,
              child: FilledButton(onPressed: _submit,
                child: Text(v3Copy(context, zh: '提交提现申请',
                  en: 'Submit withdrawal', tw: '提交提領申請')))),
          ]))));
  }
}

class _AllAmountButton extends StatelessWidget {
  const _AllAmountButton({required this.onTap});
  final VoidCallback onTap;
  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return TextButton(onPressed: onTap,
      style: TextButton.styleFrom(foregroundColor: p.lycheeInk,
        padding: const EdgeInsets.symmetric(horizontal: 12),
        minimumSize: const Size(0, 40),
        tapTargetSize: MaterialTapTargetSize.shrinkWrap,
        textStyle: V3MobileDesign.buttonLabel(context,
          fontSize: 12, fontWeight: FontWeight.w800)),
      child: Text(v3Copy(context, zh: '全部', en: 'All', tw: '全部')));
  }
}

class _WithdrawRequest {
  const _WithdrawRequest({required this.amount, required this.account,
    required this.method});
  final double amount;
  final String account;
  final String method;
}

