import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:litchi_client/v3/theme/v3_palette.dart';
import 'package:litchi_client/v3/ui/v3_components.dart';

void main() {
  setUpAll(() async {
    final fontFile = File(const String.fromEnvironment(
      'AUDIT_FONT_PATH',
      defaultValue: 'C:/Windows/Fonts/msyh.ttc',
    ));
    // Layout assertions also run on Linux CI without workstation fonts.
    if (!fontFile.existsSync()) return;
    for (final family in ['Segoe UI', 'Segoe UI Variable', 'SF Pro Text', 'Microsoft YaHei UI', 'Roboto', 'Noto Sans', 'sans-serif']) {
      final font = FontLoader(family);
      font.addFont(Future.value(ByteData.sublistView(
        fontFile.readAsBytesSync(),
      )));
      await font.load();
    }
  });

  for (final mode in [ThemeMode.light, ThemeMode.dark]) {
    for (final scale in [1.0, 2.0]) {
      testWidgets('full money ${mode.name} scale $scale', (tester) async {
        tester.view.devicePixelRatio = 1;
        tester.view.physicalSize = const Size(360, 800);
        addTearDown(tester.view.reset);
        await tester.pumpWidget(MaterialApp(
          theme: V3Theme.light(), darkTheme: V3Theme.dark(), themeMode: mode,
          home: Builder(builder: (context) {
            final p = V3Palette.of(context);
            return MediaQuery(
              data: MediaQuery.of(context).copyWith(textScaler: TextScaler.linear(scale)),
              child: RepaintBoundary(
                key: const ValueKey('money-preview'),
                child: Scaffold(backgroundColor: p.canvas,
                  body: SingleChildScrollView(padding: const EdgeInsets.fromLTRB(18, 30, 18, 24),
                    child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                      Text('订单金额卡', style: TextStyle(color: p.ink, fontSize: 22, fontWeight: FontWeight.w700)),
                      const SizedBox(height: 6),
                      Text('360dp 窄屏 · 演示数据', style: TextStyle(color: p.inkMuted, fontSize: 12)),
                      const SizedBox(height: 24),
                      Row(children: [
                        Expanded(child: V3MetricTile(label: '全部订单', value: '128', accent: p.lychee)),
                        const SizedBox(width: 12),
                        Expanded(child: V3MetricTile(label: '待处理', value: '2', accent: p.warning)),
                        const SizedBox(width: 12),
                        Expanded(child: V3MetricTile(label: '已完成', value: '126', accent: p.success)),
                      ]),
                      const SizedBox(height: 12),
                      SizedBox(width: double.infinity, child: V3MetricTile(label: '已完成金额', value: '¥1234567.89', accent: p.aqua, showFullValue: true)),
                      const SizedBox(height: 24),
                      Text('长金额压力测试', style: TextStyle(color: p.inkMuted, fontSize: 12)),
                      const SizedBox(height: 12),
                      SizedBox(width: double.infinity, child: V3MetricTile(label: '已完成金额', value: '¥123456789012345678.90', accent: p.aqua, showFullValue: true)),
                    ]),
                  ),
                ),
              ),
            );
          }),
        ));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
        for (final value in ['¥1234567.89', '¥123456789012345678.90']) {
          final text = tester.widget<Text>(find.text(value));
          expect(text.maxLines, isNull);
          expect(text.overflow, TextOverflow.visible);
          final paragraph = tester.renderObject<RenderParagraph>(find.text(value));
          expect(paragraph.didExceedMaxLines, isFalse);
        }
        if (scale == 1 && const bool.fromEnvironment('UPDATE_AUDIT_SHOTS')) {
          final boundary = tester.renderObject<RenderRepaintBoundary>(find.byKey(const ValueKey('money-preview')));
          await tester.runAsync(() async {
            final image = await boundary.toImage(pixelRatio: 2);
            final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
            File('design/money-card-${mode.name}.png').writeAsBytesSync(bytes!.buffer.asUint8List());
            image.dispose();
          });
        }
      });
    }
  }
}
