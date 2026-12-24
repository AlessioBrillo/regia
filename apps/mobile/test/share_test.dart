// Text from and to other apps: it fills the capture field and is never stored by itself.
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:regia/main.dart';
import 'package:regia/regia.dart';
import 'package:regia/share.dart';

import 'flow_test.dart' show FakeCore;

/// Another app: [incoming] is what it shares, [sent] what Regìa gave it.
class FakeShare {
  String? incoming;
  final sent = <String>[];
  void Function()? arrived;

  late final bridge = ShareBridge(
    take: () async {
      final text = incoming;
      incoming = null;
      return text;
    },
    send: (text) async => sent.add(text),
    listen: (onArrived) => arrived = onArrived,
  );
}

void main() {
  final now = DateTime(2025, 12, 10, 20);

  Future<void> pump(
    WidgetTester tester,
    FakeCore core,
    FakeShare share, {
    bool onboarding = false,
  }) async {
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => now),
        sync: (_, [_]) async {},
        share: share.bridge,
        showOnboarding: onboarding,
      ),
    );
    await tester.pumpAndSettle();
  }

  String field(WidgetTester tester) =>
      tester.widget<TextField>(find.byType(TextField)).controller!.text;

  testWidgets('a text shared with the app closed waits for the welcome page', (
    tester,
  ) async {
    final core = FakeCore(now);
    final share = FakeShare()..incoming = 'Ritirare il pacco domani alle 10';
    await pump(tester, core, share, onboarding: true);
    await tester.tap(find.text('Inizia'));
    await tester.pumpAndSettle();
    expect(field(tester), 'Ritirare il pacco domani alle 10');
    expect(core.notes, isEmpty, reason: 'only the person stores it');

    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(core.notes.single['due_confirmed'], true);
  });

  testWidgets('a text shared with the app open is added to what was typed', (
    tester,
  ) async {
    final core = FakeCore(now);
    final share = FakeShare();
    await pump(tester, core, share);
    await tester.enterText(find.byType(TextField), 'Chiamare Anna');
    await tester.tap(find.text('Famiglia'));
    await tester.pumpAndSettle();

    share.incoming = 'Portare la torta';
    share.arrived!();
    await tester.pumpAndSettle();
    expect(field(tester), 'Chiamare Anna\nPortare la torta');
    expect(core.notes, isEmpty);
  });

  testWidgets('a copied message is pasted with one tap', (tester) async {
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (call) async => call.method == 'Clipboard.getData'
          ? {'text': '[24/12, 10:15] Anna: porta il pane'}
          : null,
    );
    await pump(tester, FakeCore(now), FakeShare());
    await tester.tap(find.byTooltip('Incolla un messaggio'));
    await tester.pumpAndSettle();
    expect(field(tester), 'porta il pane');
  });

  testWidgets('a note is sent with its date, says it leaves, and stays open', (
    tester,
  ) async {
    final core = FakeCore(now);
    final share = FakeShare();
    await pump(tester, core, share);
    await tester.enterText(find.byType(TextField), 'Ritirare il pacco');
    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();

    await tester.tap(find.text('Ritirare il pacco'));
    await tester.pumpAndSettle();
    expect(find.textContaining('esce dalla cifratura'), findsOneWidget);
    await tester.tap(find.text('Invia a…'));
    await tester.pumpAndSettle();
    expect(share.sent, ['Ritirare il pacco\ngio 11 dic, 10:00']);
    expect(core.notes, hasLength(1));
  });

  test('shared text is cleaned of chat stamps and bounded', () {
    expect(
      cleanShared('[24/12, 10:15] Anna: pane\r\n[10:16, 24/12/2026] Zio B: ok'),
      (text: 'pane\nok', cut: false),
    );
    expect(cleanShared('Nota: [urgente] vedi 10:15: qui').text, contains(']'));
    expect(cleanShared('[1] Nota: latte').text, '[1] Nota: latte');
    expect(cleanShared('[9:05 PM, 12/24/2026] Anna: ok').text, 'ok');
    final long = cleanShared('😀' * (maxShared + 1));
    expect(long.cut, true);
    expect(long.text.runes.length, maxShared);
  });
}
