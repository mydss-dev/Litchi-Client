import 'package:flutter/widgets.dart';
import '../theme/v3_motion.dart';

/// One clock for visible placeholders, idle when no placeholders need motion.
class V3SkeletonScope extends StatefulWidget {
  const V3SkeletonScope({super.key, required this.child});
  final Widget child;

  @override
  State<V3SkeletonScope> createState() => _V3SkeletonScopeState();
}

class _V3SkeletonScopeState extends State<V3SkeletonScope>
    with SingleTickerProviderStateMixin, WidgetsBindingObserver {
  late final AnimationController _clock = AnimationController(
    vsync: this,
    duration: V3Motion.loadingCycle,
  );
  late final V3SkeletonClock _source = V3SkeletonClock(_clock, _syncLater);
  bool _active = true;
  bool _scheduled = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    final state = WidgetsBinding.instance.lifecycleState;
    _active = state == null || state == AppLifecycleState.resumed;
  }

  void _syncLater() {
    if (_scheduled) return;
    _scheduled = true;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _scheduled = false;
      if (!mounted) return;
      if (_active && _source._clients.isNotEmpty) {
        if (!_clock.isAnimating) _clock.repeat();
      } else {
        _clock.stop();
      }
    });
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    _active = state == AppLifecycleState.resumed;
    if (!_active) _clock.stop();
    _syncLater();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _clock.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) =>
      _SkeletonClockScope(source: _source, child: widget.child);
}

class V3SkeletonClock {
  V3SkeletonClock(this.animation, this._onChange);
  final Animation<double> animation;
  final VoidCallback _onChange;
  final Set<Object> _clients = {};

  static V3SkeletonClock? of(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<_SkeletonClockScope>()?.source;

  void attach(Object client) {
    if (_clients.add(client)) _onChange();
  }

  void detach(Object client) {
    if (_clients.remove(client)) _onChange();
  }
}

class _SkeletonClockScope extends InheritedWidget {
  const _SkeletonClockScope({required this.source, required super.child});
  final V3SkeletonClock source;
  @override
  bool updateShouldNotify(_SkeletonClockScope oldWidget) =>
      source != oldWidget.source;
}
