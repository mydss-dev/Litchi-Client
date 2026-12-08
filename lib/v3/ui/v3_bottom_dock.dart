import 'package:material_ui/material_ui.dart';
import 'package:flutter/services.dart';

import '../../app/app_controller.dart';
import '../../shared/theme/app_icons.dart';
import '../app/v3_nav.dart';
import '../theme/v3_motion.dart';
import '../theme/v3_palette.dart';

/// The phone dock: a white capsule with four tabs, where the current tab is a
/// solid ink pill holding its own icon and label.
///
/// The capsule is at least 58dp tall, with an icon over an 11dp label, full
/// capsule, one hairline and a soft shadow. Selection is a filled pill rather
/// than a tint, so the current tab stays readable in both brightness modes
/// without a second icon weight.
class V3BottomDock extends StatelessWidget {
  const V3BottomDock({
    super.key,
    required this.controller,
    required this.items,
  });

  final AppController controller;
  final List<V3NavItem> items;

  static const double height = 58;
  static const double _radius = 29;

  /// Total vertical space the dock occupies inside the shell's SafeArea:
  /// 6dp top/bottom padding around the 58dp capsule.
  static const double footprint = height + 12;

  /// Bottom clearance every primary tab's scroll container must reserve so
  /// the last card scrolls fully above the floating dock: the shell-injected
  /// bottom padding (dock height + system gesture inset) plus 24dp of
  /// breathing room.
  ///
  /// Read `padding.bottom`, not `viewPadding.bottom`: the shell's
  /// `Scaffold(extendBody: true)` clears viewPadding inside the body subtree
  /// and folds the dock + gesture inset into padding instead. Using the
  /// zeroed viewPadding here left floating pills a full gesture-bar short
  /// and let the dock cover them on real devices. `padding.bottom` already
  /// includes [footprint], so it must not be added again.
  static double clearance(BuildContext context) =>
      MediaQuery.paddingOf(context).bottom + 24;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final selectedIndex = selectedPrimaryIndex(controller.page) ?? 0;
    return SafeArea(
      top: false,
      left: false,
      right: false,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(14, 6, 14, 6),
        child: Container(
          constraints: const BoxConstraints(minHeight: height),
          padding: const EdgeInsets.all(5),
          decoration: BoxDecoration(
            color: p.surface,
            borderRadius: BorderRadius.circular(_radius),
            border: Border.all(color: p.line.withValues(alpha: .7)),
            boxShadow: p.shadows,
          ),
          // Four items only: intrinsic height lets every pill share the
          // tallest scaled label without suppressing system text sizing.
          child: IntrinsicHeight(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                for (var i = 0; i < items.length; i++)
                  Expanded(
                    child: _DockTab(
                      key: ValueKey('v3-dock-${items[i].page.name}'),
                      icon: items[i].icon,
                      label: items[i].localizedLabel(context),
                      selected: i == selectedIndex,
                      onTap: () => controller.goToPage(items[i].page),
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

class _DockTab extends StatefulWidget {
  const _DockTab({
    super.key,
    required this.icon,
    required this.label,
    required this.selected,
    required this.onTap,
  });

  final IconData icon;
  final String label;
  final bool selected;
  final VoidCallback onTap;

  @override
  State<_DockTab> createState() => _DockTabState();
}

class _DockTabState extends State<_DockTab> {
  bool _pressed = false;
  bool _focused = false;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    // Coral pill: the selected tab carries the brand accent, matching the
    // primary buttons. onLychee is the palette's on-coral foreground.
    final pill = p.lychee;
    final onPill = p.onLychee;
    final idle = _pressed ? p.ink : p.inkMuted;
    final duration = v3ReducedMotion(context)
        ? Duration.zero
        : const Duration(milliseconds: 220);

    return Semantics(
      button: true,
      selected: widget.selected,
      label: widget.label,
      child: FocusableActionDetector(
        mouseCursor: SystemMouseCursors.click,
        onShowFocusHighlight: (value) => setState(() => _focused = value),
        shortcuts: const {
          SingleActivator(LogicalKeyboardKey.enter): ActivateIntent(),
          SingleActivator(LogicalKeyboardKey.space): ActivateIntent(),
        },
        actions: {
          ActivateIntent: CallbackAction<ActivateIntent>(
            onInvoke: (_) {
              widget.onTap();
              return null;
            },
          ),
        },
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTapDown: (_) => setState(() => _pressed = true),
          onTapCancel: () => setState(() => _pressed = false),
          onTapUp: (_) => setState(() => _pressed = false),
          onTap: widget.onTap,
          child: AnimatedContainer(
            constraints: const BoxConstraints(minHeight: 48),
            padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 4),
            duration: duration,
            curve: V3Motion.ease,
            decoration: BoxDecoration(
              color: widget.selected ? pill : Colors.transparent,
              borderRadius: BorderRadius.circular(24),
            ),
            foregroundDecoration: BoxDecoration(
              borderRadius: BorderRadius.circular(24),
              border: Border.all(
                color: _focused ? p.ink : Colors.transparent,
                width: 2,
              ),
            ),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Icon(
                  widget.icon,
                  size: AppIconSize.lg,
                  color: widget.selected ? onPill : idle,
                ),
                const SizedBox(height: 3),
                Text(
                  widget.label,
                  textAlign: TextAlign.center,
                  style: TextStyle(
                    fontSize: 11,
                    height: 1.1,
                    letterSpacing: .1,
                    fontWeight: widget.selected
                        ? FontWeight.w700
                        : FontWeight.w500,
                    color: widget.selected ? onPill : idle,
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
