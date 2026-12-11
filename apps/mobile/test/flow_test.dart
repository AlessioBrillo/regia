// The note -> proposal -> confirmation -> scheduled reminder flow, against a fake core that answers like regia-mobile.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:regia/main.dart';
import 'package:regia/regia.dart';

/// A fake of the Rust core: enough of the JSON protocol for the UI flow.
class FakeCore {
  FakeCore(this.now);
  final DateTime now;
  final notes = <Map<String, Object?>>[];

  String call(String request) {
    final r = jsonDecode(request) as Map<String, dynamic>;
    Object? ok;
    switch (r['op']) {
      case 'capture':
        final text = r['text'] as String;
        if (text.trim().isEmpty) {
          return jsonEncode({
            'error': {'kind': 'blank', 'message': ''},
          });
        }
        final at = DateTime(now.year, now.month, now.day + 1, 10);
        final note = {
          'id': 'n${notes.length}',
          'text': text,
          'status': 'open',
          'due': rfc3339(at),
          'due_confirmed': false,
          'notification_id': notes.length + 1,
        };
        notes.add(note);
        ok = {
          'note': note,
          'proposal': {
            'kind': 'at',
            'at': rfc3339(at),
            'evidence': 'domani alle 10',
          },
        };
      case 'confirm':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        note['due'] = r['due'];
        note['due_confirmed'] = true;
        ok = note;
      case 'complete':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        notes.remove(note);
        ok = {...note, 'status': 'done'};
      case 'notes':
        ok = notes;
      case 'reminders':
        ok = notes.where((n) => n['due_confirmed'] == true).toList();
    }
    return jsonEncode({'ok': ok});
  }
}

void main() {
  testWidgets('a note is reminded only after the person confirms it', (
    tester,
  ) async {
    final now = DateTime(2025, 12, 10, 20);
    final core = FakeCore(now);
    final scheduled = <List<Note>>[];
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => now),
        sync: (due) async => scheduled.add(due),
      ),
    );
    expect(find.text('Nessuna nota aperta.'), findsOneWidget);

    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    expect(find.text('Scrivi qualcosa prima.'), findsOneWidget);

    await tester.enterText(
      find.byType(TextField),
      'Chiamare il dentista domani alle 10',
    );
    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    expect(find.text('Ti ricordo gio 11 dic, 10:00?'), findsOneWidget);
    expect(find.text('Ho letto: «domani alle 10»'), findsOneWidget);
    expect(scheduled.last, isEmpty, reason: 'a proposed date is not reminded');

    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(scheduled.last.single.text, 'Chiamare il dentista domani alle 10');
    expect(find.byIcon(Icons.notifications_active), findsOneWidget);

    await tester.tap(find.byType(Checkbox));
    await tester.pumpAndSettle();
    expect(find.text('Nessuna nota aperta.'), findsOneWidget);
    expect(scheduled.last, isEmpty);
  });

  test(
    'a proposed time keeps its wall clock across a daylight-saving change',
    () {
      // Captured in winter (+01:00) for a day in summer: still 10:00 on the clock that day.
      final p = Proposal.fromJson({
        'kind': 'at',
        'at': '2026-04-02T10:00:00+01:00',
        'evidence': 'il 2 aprile alle dieci',
      });
      expect([p.at!.hour, p.at!.minute, p.at!.isUtc], [10, 0, false]);
    },
  );

  testWidgets('a failed scheduling is reported, not swallowed', (tester) async {
    final now = DateTime(2025, 12, 10, 20);
    final core = FakeCore(now);
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => now),
        sync: (_) async => throw StateError('plugin down'),
      ),
    );
    await tester.pumpAndSettle();
    expect(
      find.textContaining('promemoria non sono stati programmati'),
      findsOneWidget,
    );
  });

  test('rfc3339 keeps the local offset', () {
    final s = rfc3339(DateTime(2025, 12, 10, 20, 5, 9));
    expect(s, startsWith('2025-12-10T20:05:09'));
    expect(
      DateTime.parse(s).isAtSameMomentAs(DateTime(2025, 12, 10, 20, 5, 9)),
      isTrue,
    );
  });
}
