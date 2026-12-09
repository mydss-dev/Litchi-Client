import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';
import 'package:country_flags/country_flags.dart';

import '../../config/app_config.dart';
import '../../app/app_controller.dart';
import 'v3_locale_copy.dart';
import 'v3_mobile_components.dart';
import 'v3_skeleton_scope.dart';

import '../theme/v3_motion.dart';
import '../theme/v3_palette.dart';
import '../../shared/theme/app_icons.dart';

class V3NodeFlag extends StatelessWidget {
  const V3NodeFlag({super.key, required this.code, this.large = false});
  final String code;

  /// The dashboard's identity tile scale-up: 33x22 keeps the exact 3:2 flag
  /// ratio while filling the 48px tile, where the default 28x20 read as a
  /// stamp floating in a box. List rows keep the compact default.
  final bool large;

  @override
  Widget build(BuildContext context) {
    final width = large ? 33.0 : 28.0;
    final height = large ? 22.0 : 20.0;
    if (!RegExp(r'^[A-Za-z]{2}$').hasMatch(code.trim())) {
      return SizedBox(
        width: width,
        height: height,
        child: Icon(AppIcons.globe, size: height),
      );
    }
    // Hairline in the shared line colour: white-field flags (US, JP) sit on
    // light raised tiles in light mode and dissolve without an edge.
    return Container(
      width: width,
      height: height,
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(V3Radius.glyph),
        border: Border.all(color: V3Palette.of(context).line, width: 0.5),
      ),
      child: CountryFlag.fromCountryCode(
        code.trim(),
        theme: ImageTheme(
          width: width,
          height: height,
          shape: const RoundedRectangle(V3Radius.glyph),
        ),
      ),
    );
  }
}

class V3Panel extends StatelessWidget {
  const V3Panel({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(20),
    this.tone = V3PanelTone.surface,
    this.radius = V3Radius.card,
  });

  final Widget child;
  final EdgeInsetsGeometry padding;
  final V3PanelTone tone;
  final double radius;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final color = switch (tone) {
      V3PanelTone.surface => p.surface,
      V3PanelTone.raised => p.surfaceRaised,
      V3PanelTone.hero => p.hero,
      V3PanelTone.signal => p.lychee,
    };
    // The hairline rides along with the ambient shadow — layering needs line
    // and light together (see [V3Palette.hairline]); the solid signal tone is
    // the one flat, borderless exception.
    return Container(
      padding: padding,
      decoration: BoxDecoration(
        color: color,
        borderRadius: BorderRadius.circular(radius),
        border: tone == V3PanelTone.signal
            ? null
            : Border.all(color: p.hairline),
        boxShadow: tone == V3PanelTone.signal ? null : p.shadows,
      ),
      child: child,
    );
  }
}

/// Which palette colour a [V3Panel] is painted with.
///
/// Large panels paint with `hero`; `ink` is reserved for text.
enum V3PanelTone { surface, raised, hero, signal }

/// The border for a chip that has a chosen state.
///
/// [ChoiceChip.side] is a plain [BorderSide] rather than a state-resolved
/// property, so it cannot come from `ChipThemeData` with two values and every
/// selectable chip has to ask for its own. All of them want the same answer:
/// the brand colour when chosen, nothing otherwise — the surfaceRaised fill
/// already separates an idle chip, and borders are reserved for emphasis.
BorderSide v3ChipSide(V3Palette p, {required bool selected}) => selected
    ? BorderSide(color: p.lychee, width: 1.5)
    : const BorderSide(color: Colors.transparent);

/// A grey block standing in for a value that has not loaded yet.
///
/// Loading lists render these in place of their text and icon blocks, so the
/// first frame already occupies the layout the loaded list will. A centred
/// spinner instead sits alone and then the list snaps in from the left — which
/// reads as a flash and a misalignment on every open.
class V3SkeletonBlock extends StatefulWidget {
  const V3SkeletonBlock({
    super.key,
    this.width,
    required this.height,
    this.radius = V3Radius.control,
  });

  final double? width;
  final double height;
  final double radius;

  @override
  State<V3SkeletonBlock> createState() => _V3SkeletonBlockState();
}

class _V3SkeletonBlockState extends State<V3SkeletonBlock> {
  V3SkeletonClock? _clock;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final next =
        !v3ReducedMotion(context) &&
            !(MediaQuery.maybeHighContrastOf(context) ?? false) &&
            TickerMode.valuesOf(context).enabled
        ? V3SkeletonClock.of(context)
        : null;
    if (next == _clock) return;
    _clock?.detach(this);
    _clock = next;
    _clock?.attach(this);
  }

  @override
  void dispose() {
    _clock?.detach(this);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => ExcludeSemantics(
    child: SizedBox(
      width: widget.width ?? double.infinity,
      height: widget.height,
      child: CustomPaint(
        painter: _SkeletonPainter(
          ink: V3Palette.of(context).ink,
          radius: widget.radius,
          animation: _clock?.animation,
        ),
      ),
    ),
  );
}

class _SkeletonPainter extends CustomPainter {
  _SkeletonPainter({required this.ink, required this.radius, this.animation})
    : super(repaint: animation);
  final Color ink;
  final double radius;
  final Animation<double>? animation;

  @override
  void paint(Canvas canvas, Size size) {
    final rect = Offset.zero & size;
    final shape = RRect.fromRectAndRadius(rect, Radius.circular(radius));
    canvas.drawRRect(shape, Paint()..color = ink.withValues(alpha: .08));
    if (animation == null) return;
    final x = -size.width + animation!.value * size.width * 3;
    final band = Rect.fromLTWH(x - size.width, 0, size.width * 2, size.height);
    canvas.drawRRect(
      shape,
      Paint()
        ..shader = LinearGradient(
          colors: [
            ink.withValues(alpha: 0),
            ink.withValues(alpha: .035),
            ink.withValues(alpha: 0),
          ],
        ).createShader(band),
    );
  }

  @override
  bool shouldRepaint(_SkeletonPainter oldDelegate) =>
      ink != oldDelegate.ink ||
      radius != oldDelegate.radius ||
      animation != oldDelegate.animation;
}

/// A single summary figure on a raised panel: an accent bar, a muted label and
/// one bold number. Orders and tickets share this instead of carrying two
/// near-identical private copies; `loading` swaps the figure for a skeleton.
class V3MetricTile extends StatelessWidget {
  const V3MetricTile({
    super.key,
    required this.label,
    required this.value,
    required this.accent,
    this.loading = false,
    this.showFullValue = false,
  });

  final String label;
  final String value;
  final Color accent;
  final bool loading;

  /// Financial totals must never silently lose digits to an ellipsis.
  final bool showFullValue;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Container(
      constraints: const BoxConstraints(minHeight: 96),
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: p.surfaceRaised,
        borderRadius: BorderRadius.circular(V3Radius.panel),
      ),
      child: Row(
        children: [
          Container(
            width: 4,
            height: 44,
            decoration: BoxDecoration(
              color: accent,
              borderRadius: BorderRadius.circular(V3Radius.control),
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              mainAxisAlignment: MainAxisAlignment.center,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  label,
                  maxLines: showFullValue ? null : 1,
                  overflow: showFullValue ? TextOverflow.visible : TextOverflow.ellipsis,
                  style: TextStyle(color: p.inkMuted, fontSize: 11),
                ),
                const SizedBox(height: 4),
                if (loading)
                  const V3SkeletonBlock(width: 30, height: 16)
                else
                  Text(
                    value,
                    maxLines: showFullValue ? null : 1,
                    overflow: showFullValue ? TextOverflow.visible : TextOverflow.ellipsis,
                    style: TextStyle(
                      color: p.ink,
                      fontSize: 18,
                      fontWeight: FontWeight.w800,
                      fontFeatures: const [FontFeature.tabularFigures()],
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

/// One card in a page's stat band — the row of equal tiles on the canvas
/// (traffic's timing figures, invite's commission figures). The shell is
/// shared; the figure is caller-supplied so a plain count and a rolling-money
/// figure both fit without a style switch.
///
/// The content is the canonical `.metric` cell: the semantic-colored icon
/// inline before the muted label, and one 20/w700 tabular ink figure under it
/// — the dashboard gauge's voice, so every stat band in the app reads as one
/// family. Page-local value-size overrides are gone; the accent colour is the
/// only per-tile knob.
class V3StatTile extends StatelessWidget {
  const V3StatTile({
    super.key,
    required this.label,
    this.value = '',
    this.valueWidget,
    this.icon,
    this.accent,
  });

  final String label;

  /// Plain figure rendered in the band's canonical voice (20/w700 tabular
  /// ink). Ignored when [valueWidget] is provided.
  final String value;

  /// Custom figure content (rolling money, a suffix, a larger size) that
  /// replaces the plain [value] text. Callers style it 20/w700 tabular ink
  /// to stay in the family.
  final Widget? valueWidget;

  final IconData? icon;

  /// Semantic colour of the inline glyph. Use a text-safe ink variant
  /// (`successInk`, `warningInk`, ...) — the icon is no longer buffered by a
  /// wash tile, so a base fill could miss contrast on light surfaces.
  final Color? accent;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final accentColor = accent ?? p.lycheeInk;
    return Container(
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: p.surface,
        borderRadius: BorderRadius.circular(V3Radius.card),
        border: Border.all(color: p.hairline),
        boxShadow: p.shadows,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.center,
        mainAxisSize: MainAxisSize.min,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            mainAxisSize: MainAxisSize.min,
            children: [
              if (icon != null) ...[
                Icon(icon, color: accentColor, size: 16),
                const SizedBox(width: 6),
              ],
              Flexible(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: p.inkMuted,
                    fontSize: 11,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          // FittedBox guard: a long figure scales down instead of clipping
          // into the tile's right padding on narrow phones.
          valueWidget ??
              FittedBox(
                fit: BoxFit.scaleDown,
                alignment: Alignment.center,
                child: Text(
                  value,
                  maxLines: 1,
                  style: TextStyle(
                    color: p.ink,
                    fontSize: 22,
                    fontWeight: FontWeight.w700,
                    fontFeatures: const [FontFeature.tabularFigures()],
                  ),
                ),
              ),
        ],
      ),
    );
  }
}

/// Consistent primary-tab heading for Android/iOS: title above subtitle.
/// Secondary screens keep [V3PageHeader] with their back navigation.
/// All four main tabs use the same sizing, spacing and muted subtitle ink.
class V3PrimaryPageHeader extends StatelessWidget {
  const V3PrimaryPageHeader({
    super.key,
    required this.title,
    required this.subtitle,
    this.trailing,
  });

  final String title;
  final String subtitle;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Row(
      crossAxisAlignment: CrossAxisAlignment.center,
      children: [
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                title,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: p.ink,
                  fontSize: 28,
                  height: 1.08,
                  fontWeight: FontWeight.w800,
                  letterSpacing: -0.3,
                ),
              ),
              const SizedBox(height: 6),
              Text(
                subtitle,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: p.inkMuted,
                  fontSize: 12,
                  height: 1.3,
                  fontWeight: FontWeight.w400,
                ),
              ),
            ],
          ),
        ),
        if (trailing != null) ...[
          const SizedBox(width: 12),
          trailing!,
        ],
      ],
    );
  }
}

/// Shared text-only filter chip for mobile Plan and Nodes screens.
/// Selected, idle and pressed states have identical geometry and colour in
/// both places; the parent owns the horizontal scroll layout.
class V3MobileFilterChip extends StatelessWidget {
  const V3MobileFilterChip({
    super.key,
    required this.label,
    required this.selected,
    required this.onTap,
  });

  final String label;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final selectedFill = V3MobileDesign.isDark(context) ? p.ink : p.night;
    return Material(
      color: selected ? selectedFill : V3MobileDesign.card(context),
      shape: StadiumBorder(side: BorderSide(
        color: selected ? selectedFill : V3MobileDesign.stroke(context))),
      child: InkWell(
        borderRadius: BorderRadius.circular(99),
        onTap: onTap,
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: 44),
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
            child: Text(label, maxLines: 1,
              style: TextStyle(
                fontSize: 12, fontWeight: FontWeight.w700,
                color: selected
                    ? (V3MobileDesign.isDark(context) ? p.night : Colors.white)
                    : p.inkMuted)),
          ),
        ),
      ),
    );
  }
}

/// Shared page header for the Litchi mobile design system.
///
/// Primary tabs render a plain heading. Secondary pages use exactly the same
/// toolbar with a 44dp back affordance, compact title and optional subtitle.
/// The desktop rail owns navigation, so its page header stays unchanged.
class V3PageHeader extends StatelessWidget {
  const V3PageHeader({
    super.key,
    required this.title,
    this.subtitle,
    this.trailing,
    this.backPage,
    this.onBack,
  });

  final String title;
  final String? subtitle;
  final Widget? trailing;
  final AppPage? backPage;
  final VoidCallback? onBack;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final mobile = MediaQuery.sizeOf(context).width < 760;
    final canGoBack = mobile && (backPage != null || onBack != null);

    if (canGoBack) {
      return Row(
        children: [
          SizedBox(
            width: 43,
            height: 44,
            child: IconButton(
              key: const ValueKey('v3-mobile-secondary-back'),
              tooltip: v3Copy(context,
                zh: '返回我的', en: 'Back to account', tw: '返回我的'),
              padding: EdgeInsets.zero,
              icon: Icon(AppIcons.chevronLeft,
                size: 19, color: p.ink),
              onPressed: onBack ?? () => AppScope.read(context).goToPage(backPage!),
            ),
          ),
          const SizedBox(width: 5),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Text(title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: p.ink, fontSize: 21, height: 1.12,
                    fontWeight: FontWeight.w700,
                    letterSpacing: -.3,
                  )),
                if (subtitle != null && !mobile) ...[
                  const SizedBox(height: 4),
                  Text(subtitle!,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: p.inkMuted, fontSize: 12)),
                ],
              ],
            ),
          ),
          ?trailing,
        ],
      );
    }

    return Row(
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        Expanded(
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Flexible(
                child: Text(title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: p.ink,
                    fontSize: mobile ? 28 : 32,
                    height: 1.05,
                    fontWeight: mobile ? FontWeight.w700 : FontWeight.w800,
                    letterSpacing: -0.2,
                  )),
              ),
              if (subtitle != null) ...[
                const SizedBox(width: 10),
                Flexible(
                  child: Padding(
                    padding: const EdgeInsets.only(bottom: 3),
                    child: Text(subtitle!,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: p.inkMuted,
                        fontSize: mobile ? 12 : 14,
                        letterSpacing: -0.2,
                      ),
                    ),
                  ),
                ),
              ],
            ],
          ),
        ),
        ?trailing,
      ],
    );
  }
}

class V3ActionButton extends StatelessWidget {
  const V3ActionButton({
    super.key,
    required this.label,
    required this.onPressed,
    this.icon,
    this.secondary = false,
    this.busy = false,
  });

  final String label;
  final VoidCallback? onPressed;
  final IconData? icon;
  final bool secondary;
  final bool busy;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    // Busy keeps the label and swaps it into the icon slot, so the button
    // width does not jump when the spinner replaces the leading glyph.
    final child = Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        if (busy)
          SizedBox(
            width: 16,
            height: 16,
            // An uncolored spinner resolves to ColorScheme.primary, which is
            // the same lychee as the primary button's own fill — invisible.
            // The secondary button sits on the canvas, where lychee reads.
            child: CircularProgressIndicator(
              strokeWidth: 2,
              color: secondary ? p.lychee : p.onLychee,
            ),
          )
        else if (icon != null) ...[
          Icon(icon, size: 16),
          const SizedBox(width: 8),
        ],
        Text(label),
      ],
    );
    return SizedBox(
      height: 44,
      child: secondary
          ? OutlinedButton(
              onPressed: busy ? null : onPressed,
              style: OutlinedButton.styleFrom(
                foregroundColor: p.ink,
                side: BorderSide(color: p.line),
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(V3Radius.field),
                ),
              ),
              child: child,
            )
          : FilledButton(
              onPressed: busy ? null : onPressed,
              style: FilledButton.styleFrom(
                backgroundColor: p.lychee,
                foregroundColor: p.onLychee,
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(V3Radius.field),
                ),
              ),
              child: child,
            ),
    );
  }
}

/// A tappable surface whose ink paints on its own local Material instead of
/// the root one, so the press/hover highlight stays visible inside V3's
/// opaque panels and cards — a bare InkWell paints on the nearest ancestor
/// Material, which sits below the card fill. Nest [V3Pressable] inside the
/// existing decorated Container: decoration and animation stay where they
/// are, the ink lands above them.
class V3Pressable extends StatefulWidget {
  const V3Pressable({
    super.key,
    required this.onTap,
    required this.child,
    this.borderRadius,
    this.hoverTint,
  });

  final VoidCallback? onTap;
  final Widget child;
  final BorderRadius? borderRadius;

  /// Opt-in hover state layer (Material 3's ~8% ink wash), tinted from the
  /// palette instead of the theme default. When null -- the default -- the
  /// widget keeps the stock InkWell hover so existing call sites are
  /// untouched. The tint fades on [V3Motion.fast]; reduced motion lands
  /// immediately.
  final Color? hoverTint;

  @override
  State<V3Pressable> createState() => _V3PressableState();
}

class _V3PressableState extends State<V3Pressable> {
  bool _hovering = false;

  @override
  Widget build(BuildContext context) {
    final hoverTint = widget.hoverTint;
    final borderRadius = widget.borderRadius;
    if (hoverTint == null) {
      return Material(
        type: MaterialType.transparency,
        borderRadius: borderRadius,
        child: InkWell(
          borderRadius: borderRadius,
          onTap: widget.onTap,
          child: widget.child,
        ),
      );
    }
    return MouseRegion(
      onEnter: (_) => setState(() => _hovering = true),
      onExit: (_) => setState(() => _hovering = false),
      child: Material(
        type: MaterialType.transparency,
        borderRadius: borderRadius,
        child: InkWell(
          borderRadius: borderRadius,
          onTap: widget.onTap,
          // The animated tint below owns the hover look; the stock wash would
          // double-paint it.
          hoverColor: Colors.transparent,
          child: AnimatedContainer(
            duration: v3ReducedMotion(context)
                ? Duration.zero
                : V3Motion.fast,
            curve: V3Motion.ease,
            decoration: BoxDecoration(
              color: _hovering ? hoverTint : Colors.transparent,
              borderRadius: borderRadius,
            ),
            child: widget.child,
          ),
        ),
      ),
    );
  }
}

/// Financial values are authoritative at every frame, including first paint.
class V3RollingMoney extends StatelessWidget {
  const V3RollingMoney({
    super.key,
    required this.value,
    required this.symbol,
    this.style,
  });

  final double value;
  final String symbol;
  final TextStyle? style;

  @override
  Widget build(BuildContext context) {
    return Text(
      '$symbol${value.toStringAsFixed(2)}',
      style: style,
      softWrap: true,
    );
  }
}

class V3StatusBadge extends StatelessWidget {
  const V3StatusBadge({
    super.key,
    required this.label,
    required this.color,
    this.compact = false,
    this.icon,
  });

  final String label;
  final Color color;
  final bool compact;

  /// Optional leading glyph replacing the plain status dot (a shield for
  /// protection states). Painted in [color]; null keeps the 6px dot.
  final IconData? icon;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    // The label carries the status, so it gets the text-safe ink for the
    // fill colour instead of the ambient ink that hides the semantics.
    final ink = switch (color) {
      _ when color == p.lychee => p.lycheeInk,
      _ when color == p.success => p.successInk,
      _ when color == p.warning => p.warningInk,
      _ when color == p.danger => p.dangerInk,
      // Untested latency badges pass inkMuted; grey-on-grey keeps them as
      // quiet as the card's grey 未测速 text instead of near-black.
      _ when color == p.inkMuted => p.inkMuted,
      _ => p.ink,
    };
    return Container(
      padding: EdgeInsets.symmetric(
        horizontal: compact ? 8 : 10,
        vertical: compact ? 5 : 7,
      ),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(99),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          icon != null
              ? Icon(icon, size: 13, color: color)
              : Container(
                  width: 6,
                  height: 6,
                  decoration: BoxDecoration(
                    color: color,
                    shape: BoxShape.circle,
                  ),
                ),
          const SizedBox(width: 7),
          Text(
            label.toUpperCase(),
            style: TextStyle(
              color: ink,
              fontSize: 11,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.8,
            ),
          ),
        ],
      ),
    );
  }
}

/// The one V3 toggle switch: lychee track when on, a raised grey track and
/// knob when off. A null [onChanged] disables the toggle while work is in
/// flight.
class V3Switch extends StatelessWidget {
  const V3Switch({super.key, required this.value, this.onChanged});

  final bool value;
  final ValueChanged<bool>? onChanged;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    // Touch carries the 48px target floor (Material 3 and Apple HIG agree):
    // the track keeps its 52x30 silhouette and the extra height wraps around
    // it, the way Material's own Switch sizes its hit area.
    final touch = defaultTargetPlatform == TargetPlatform.android ||
        defaultTargetPlatform == TargetPlatform.iOS;
    final VoidCallback? toggle =
        onChanged == null ? null : () => onChanged!(!value);
    final knob = AnimatedAlign(
      duration: v3ReducedMotion(context) ? Duration.zero : V3Motion.fast,
      curve: V3Motion.ease,
      alignment: value ? Alignment.centerRight : Alignment.centerLeft,
      child: Container(
        width: 22,
        height: 22,
        decoration: BoxDecoration(
          color: value ? p.onLychee : p.inkMuted,
          shape: BoxShape.circle,
        ),
      ),
    );
    final track = AnimatedContainer(
      duration: v3ReducedMotion(context) ? Duration.zero : V3Motion.fast,
      width: 52,
      height: 30,
      padding: const EdgeInsets.all(4),
      decoration: BoxDecoration(
        color: value ? p.lychee : p.surfaceRaised,
        borderRadius: BorderRadius.circular(99),
      ),
      // V3Pressable rides inside the track so the press ink lands on the
      // track itself instead of on a Material beneath its opaque fill. On
      // touch the layer lifts above the track to own the full target --
      // beneath the opaque fill its ink would never show.
      child: touch
          ? knob
          : V3Pressable(
              onTap: toggle,
              borderRadius: BorderRadius.circular(99),
              child: knob,
            ),
    );
    return Semantics(
      button: true,
      toggled: value,
      child: touch
          ? SizedBox(
              width: 52,
              height: 48,
              child: Stack(
                alignment: Alignment.center,
                children: [
                  track,
                  Positioned.fill(
                    child: V3Pressable(
                      onTap: toggle,
                      borderRadius: BorderRadius.circular(99),
                      child: const SizedBox.expand(),
                    ),
                  ),
                ],
              ),
            )
          : track,
    );
  }
}

class V3SectionLabel extends StatelessWidget {
  const V3SectionLabel(this.text, {super.key});

  final String text;

  @override
  Widget build(BuildContext context) =>
      Text(text.toUpperCase(), style: Theme.of(context).textTheme.labelSmall);
}

/// A titled panel of navigation rows.
///
/// The compact "更多" tab renders its destinations this way — a list to scan.
class V3NavPanel extends StatelessWidget {
  const V3NavPanel({super.key, required this.title, required this.children});

  final String title;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Container(
      padding: const EdgeInsets.fromLTRB(8, 10, 8, 6),
      decoration: BoxDecoration(
        color: p.surface,
        borderRadius: BorderRadius.circular(V3Radius.panel),
        border: Border.all(color: p.hairline),
        boxShadow: p.shadows,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Padding(
            padding: const EdgeInsets.only(left: 10, bottom: 6),
            child: Text(
              title,
              style: TextStyle(
                color: p.inkMuted,
                fontSize: 11,
                fontWeight: FontWeight.w800,
                letterSpacing: 1.5,
              ),
            ),
          ),
          ...children,
        ],
      ),
    );
  }
}

/// One row of a [V3NavPanel]: icon, label, and a chevron. The selected row
/// gets the same lychee tint as a selected rail item — a chevron colour alone
/// did not read as "you are here". An optional [subtitle] sits under the label
/// for rows that carry state worth surfacing at a glance (a binding status).
class V3NavRow extends StatelessWidget {
  const V3NavRow({
    super.key,
    required this.icon,
    required this.label,
    required this.selected,
    required this.onTap,
    this.subtitle,
  });

  final IconData icon;
  final String label;
  final bool selected;
  final VoidCallback onTap;
  final String? subtitle;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    // V3Pressable, not a bare InkWell: the panel below is opaque surface, so
    // a bare InkWell's hover/press ink lands on the root Material underneath
    // it and never shows. The pressable paints its own transparent Material
    // above the fill, keeping both washes visible.
    //
    // Screen readers cannot read the selection from the tint alone: the
    // active row announces as selected, mirroring the rail items (F10).
    return Semantics(
      container: true,
      selected: selected,
      child: V3Pressable(
      borderRadius: BorderRadius.circular(V3Radius.card),
      onTap: onTap,
      child: Container(
        decoration: BoxDecoration(
          color: selected ? p.lycheeSoft : Colors.transparent,
          borderRadius: BorderRadius.circular(V3Radius.card),
        ),
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 12),
        child: Row(
          children: [
            Container(
              width: 34,
              height: 34,
              decoration: BoxDecoration(
                color: selected ? p.surface : p.surfaceRaised,
                borderRadius: BorderRadius.circular(V3Radius.control),
              ),
              child: Icon(
                icon,
                size: 18,
                color: selected ? p.lycheeInk : p.inkMuted,
              ),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    label,
                    style: TextStyle(
                      color: selected ? p.lycheeInk : p.ink,
                      fontSize: 13,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                  if (subtitle != null) ...[
                    const SizedBox(height: 3),
                    Text(
                      subtitle!,
                      style: TextStyle(
                        color: p.inkMuted,
                        fontSize: 11,
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                  ],
                ],
              ),
            ),
            Icon(
              AppIcons.chevronRight,
              size: 19,
              color: selected ? p.lychee : p.inkMuted,
            ),
          ],
        ),
      ),
      ),
    );
  }
}

/// The Litchi mark.
///
/// The box shows the bundle's brand icon (CI bakes `logo_url` into
/// `assets/images/app_icon.png`; local builds ship the default lychee). The
/// citrus squircle is kept only as the errorBuilder fallback for environments
/// where the branding step never ran.
class V3BrandMark extends StatelessWidget {
  const V3BrandMark({
    super.key,
    this.boxSize = 30,
    this.labelColor,
    this.labelSize = 15,
  });

  final double boxSize;
  final Color? labelColor;
  final double labelSize;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        SizedBox(
          width: boxSize,
          height: boxSize,
          // The baked icon carries its own rounded-square shape and
          // transparency, so it renders as-is.
          child: Image.asset(
            'assets/images/app_icon.png',
            fit: BoxFit.contain,
            errorBuilder: (_, _, _) => Container(
              decoration: BoxDecoration(
                color: p.citrus,
                borderRadius: BorderRadius.circular(boxSize / 3),
              ),
              child: Icon(
                AppIcons.brand,
                color: p.night,
                size: boxSize * 2 / 3,
              ),
            ),
          ),
        ),
        const SizedBox(width: 10),
        Text(
          AppConfig.appName,
          style: TextStyle(
            color: labelColor ?? p.ink,
            fontSize: labelSize,
            fontWeight: FontWeight.w800,
            letterSpacing: 1.8,
          ),
        ),
      ],
    );
  }
}

/// The shared dialog entrance: DLSS5's `t2-pop` -- the panel drops a step and
/// scales 0.96->1 on the spring while fading in, instead of Material's plain
/// fade. The exit runs the curve backwards on a quick ease (dialogs leave
/// faster than they arrive). Reduced motion passes straight through.
Widget v3PopTransition(
  BuildContext context,
  Animation<double> animation,
  Animation<double> secondaryAnimation,
  Widget child,
) {
  if (v3ReducedMotion(context)) return child;
  return _V3PopTransition(animation: animation, child: child);
}

/// The transition builder re-runs on every animation tick, so the curve used
/// to be rebuilt per frame -- each [CurvedAnimation] pinning a listener on
/// the route's animation that nothing ever removed (the round-3 audit's F05,
/// second site). The widget owns one curve for the route's lifetime and
/// disposes it when the route's element goes away.
class _V3PopTransition extends StatefulWidget {
  const _V3PopTransition({required this.animation, required this.child});

  final Animation<double> animation;
  final Widget child;

  @override
  State<_V3PopTransition> createState() => _V3PopTransitionState();
}

class _V3PopTransitionState extends State<_V3PopTransition> {
  CurvedAnimation? _curved;

  @override
  void initState() {
    super.initState();
    _attach();
  }

  @override
  void didUpdateWidget(_V3PopTransition oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.animation != oldWidget.animation) _attach();
  }

  void _attach() {
    _curved?.dispose();
    _curved = CurvedAnimation(
      parent: widget.animation,
      curve: V3Motion.spring,
      reverseCurve: V3Motion.ease.flipped,
    );
  }

  @override
  void dispose() {
    _curved?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final curved = _curved!;
    return FadeTransition(
      opacity: curved,
      child: SlideTransition(
        position: Tween<Offset>(
          begin: const Offset(0, -0.035),
          end: Offset.zero,
        ).animate(curved),
        child: ScaleTransition(
          scale: Tween<double>(begin: 0.96, end: 1).animate(curved),
          child: widget.child,
        ),
      ),
    );
  }
}
