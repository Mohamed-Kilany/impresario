import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:impresario_flutter/impresario_flutter.dart';
import 'package:impresario_flutter_example/main.dart';

void main() {
  testWidgets('example exposes tagged controls', (tester) async {
    final handle = Impresario.ensureSemantics();
    try {
      await tester.pumpWidget(const MaterialApp(home: ExampleHomePage()));
      await tester.pump();

      final snapshot = ImpresarioSnapshot.capture();
      expect(
        snapshot.nodes.any(
          (Map<String, Object?> node) => node['test_id'] == 'counter.value',
        ),
        isTrue,
      );
      expect(
        snapshot.nodes.any(
          (Map<String, Object?> node) => node['test_id'] == 'counter.increment',
        ),
        isTrue,
      );

      await tester.tap(find.text('Increment'));
      await tester.pump();
      expect(find.text('Count: 1'), findsOneWidget);

      await tester.tap(find.text('Open visual target'));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('visual.target')), findsOneWidget);
    } finally {
      handle.dispose();
    }
  });

  testWidgets('visual fallback target is excluded from semantics', (
    tester,
  ) async {
    final handle = Impresario.ensureSemantics();
    try {
      await tester.pumpWidget(const MaterialApp(home: VisualFallbackPage()));
      await tester.pump();

      expect(find.byKey(const Key('visual.target')), findsOneWidget);
      final snapshot = ImpresarioSnapshot.capture();
      final visibleText = snapshot.nodes
          .map(
            (Map<String, Object?> node) =>
                '${node['name'] ?? ''} ${node['text'] ?? ''}',
          )
          .join(' ');
      expect(visibleText.contains('Untagged, unlabeled target'), isFalse);
    } finally {
      handle.dispose();
    }
  });
}
