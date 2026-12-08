/// Native window chrome radius — the desktop window's outer corner.
///
/// Deliberately separate from `V3Radius`: every UI surface (controls, fields,
/// cards, panels) must use `V3Radius`, whose scale is fixed by
/// `docs/LITCHI_DESIGN_SYSTEM_V1.md`. This file used to carry a second, older
/// radius scale (`xs`…`xl`) whose names overlapped `V3Radius` with different
/// numbers; nothing outside the window frame ever read those values.
abstract final class AppRadius {
  /// Outer corner of the desktop window where the app paints the frame.
  /// macOS keeps its native corner, so it never reaches this value.
  static const double window = 18;
}
