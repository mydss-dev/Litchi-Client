import 'dart:ui' show ImageFilter;

import 'package:material_ui/material_ui.dart';

import '../theme/v3_palette.dart';

/// A shared floating material with an opaque high-contrast fallback.
class V3GlassSurface extends StatelessWidget {
  const V3GlassSurface({
    super.key,
    required this.child,
    required this.borderRadius,
  });

  final Widget child;
  final BorderRadius borderRadius;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final highContrast = MediaQuery.maybeHighContrastOf(context) ?? false;
    return DecoratedBox(
      decoration: BoxDecoration(
        borderRadius: borderRadius,
        boxShadow: p.shadows,
      ),
      child: ClipRRect(
        borderRadius: borderRadius,
        child: BackdropFilter(
          enabled: !highContrast,
          filter: ImageFilter.blur(sigmaX: 20, sigmaY: 20),
          child: DecoratedBox(
            decoration: BoxDecoration(
              color: highContrast ? p.surface : p.glass,
              borderRadius: borderRadius,
              border: Border.all(
                color: highContrast ? p.inkMuted : p.glassBorder,
              ),
            ),
            child: child,
          ),
        ),
      ),
    );
  }
}
