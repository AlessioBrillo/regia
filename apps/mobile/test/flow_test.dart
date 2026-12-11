// The note -> proposal -> confirmation -> scheduled reminder flow and the shopping list, against a fake core that
// answers like regia-mobile.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:regia/main.dart';
import 'package:regia/regia.dart';
import 'package:regia/reminders.dart';

/// A fake of the Rust core: enough of the JSON protocol for the UI flow.
class FakeCore {
  FakeCore(this.now);
  final DateTime now;
  final notes = <Map<String, Object?>>[];
  final shop = <Map<String, Object?>>[];

  /// What `suggestions` answers; a choice on one removes it, like the core.
  final suggestions = <Map<String, Object?>>[];
  final skipped = <String>[];

  Map<String, Object?> _item(String text) => {
    'id': 'i${shop.length}-$text',
    'text': text,
    'status': 'open',
    'due': null,
    'due_confirmed': false,
    'notification_id': shop.length + 100,
  };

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
        if (text.startsWith('Comprare')) {
          final note = {
            'id': 'n${notes.length}',
            'text': text,
            'status': 'open',
            'due': null,
            'due_confirmed': false,
            'notification_id': notes.length + 1,
          };
          notes.add(note);
          ok = {
            'note': note,
            'proposal': {'kind': 'nothing'},
            'items': ['latte', 'pane'],
          };
          break;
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
      case 'list':
        ok = shop;
      case 'split_items':
        ok = (r['text'] as String)
            .split(RegExp(r'[,]|\se\s'))
            .map((s) => s.trim())
            .where((s) => s.isNotEmpty)
            .toList();
      case 'file_to_list':
        notes.removeWhere((n) => n['id'] == r['id']);
        final added = [
          for (final t in (r['items'] as List).cast<String>())
            if (t.trim().isNotEmpty) _item(t.trim()),
        ];
        shop.addAll(added);
        ok = added;
      case 'add_items':
        final added = [
          for (final t in (r['items'] as List).cast<String>()) _item(t),
        ];
        shop.addAll(added);
        ok = added;
      case 'bought':
        final item = shop.firstWhere((n) => n['id'] == r['id']);
        shop.remove(item);
        ok = {...item, 'status': 'done'};
      case 'suggestions':
        ok = suggestions;
      case 'next_suggestion':
        ok = {'on': suggestions.isEmpty ? null : '2025-12-10'};
      case 'accept_suggestion':
        final s = suggestions.firstWhere((s) => s['key'] == r['key']);
        suggestions.remove(s);
        final item = _item(s['text'] as String);
        shop.add(item);
        ok = item;
      case 'skip_suggestion':
        suggestions.removeWhere((s) => s['key'] == r['key']);
        skipped.add(r['key'] as String);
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
        sync: (due, [_]) async => scheduled.add(due),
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

  testWidgets('a dictated list is filed only after the person confirms it', (
    tester,
  ) async {
    final now = DateTime(2025, 12, 10, 20);
    final core = FakeCore(now);
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => now),
        sync: (_, [_]) async {},
      ),
    );
    await tester.enterText(find.byType(TextField), 'Comprare latte e pane');
    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    expect(find.text('È una lista della spesa?'), findsOneWidget);
    expect(core.shop, isEmpty, reason: 'nothing is filed before confirming');

    await tester.tap(find.text('Aggiungi alla spesa'));
    await tester.pumpAndSettle();
    expect(core.shop.map((i) => i['text']), ['latte', 'pane']);
    expect(find.text('latte'), findsOneWidget, reason: 'the Spesa tab opens');

    await tester.tap(find.byType(Checkbox).first);
    await tester.pumpAndSettle();
    expect(find.text('latte'), findsNothing);
    expect(find.text('pane'), findsOneWidget);

    await tester.enterText(find.byType(TextField), 'uova, burro');
    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    expect(find.text('uova'), findsOneWidget);
    expect(find.text('burro'), findsOneWidget);
  });

  testWidgets('a note kept as a note is not filed to the list', (tester) async {
    final now = DateTime(2025, 12, 10, 20);
    final core = FakeCore(now);
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => now),
        sync: (_, [_]) async {},
      ),
    );
    await tester.enterText(find.byType(TextField), 'Comprare latte e pane');
    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Solo nota'));
    await tester.pumpAndSettle();
    expect(core.shop, isEmpty);
    expect(find.text('Nessuna data trovata'), findsOneWidget);
  });

  testWidgets('a habit is proposed, never added unasked, and nudged', (
    tester,
  ) async {
    final now = DateTime(2025, 12, 10, 20);
    final core = FakeCore(now);
    core.suggestions.addAll([
      {
        'key': 'latte',
        'text': 'Latte',
        'every_days': 7,
        'last': '2025-12-03',
        'trips': 3,
        'due_on': '2025-12-10',
      },
      {
        'key': 'pane',
        'text': 'Pane',
        'every_days': 3,
        'last': '2025-12-07',
        'trips': 4,
        'due_on': '2025-12-10',
      },
    ]);
    final nudges = <Nudge?>[];
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => now),
        sync: (_, [n]) async => nudges.add(n),
      ),
    );
    await tester.pumpAndSettle();
    expect(nudges.last, isNotNull, reason: 'a proposal is nudged');

    await tester.tap(find.text('Spesa'));
    await tester.pumpAndSettle();
    expect(find.text('Potrebbe servirti'), findsOneWidget);
    expect(find.textContaining('di solito ogni 7 giorni'), findsOneWidget);
    expect(core.shop, isEmpty, reason: 'proposed, not added');

    await tester.tap(find.text('Aggiungi').first);
    await tester.pumpAndSettle();
    expect(core.shop.map((i) => i['text']), ['Latte']);

    await tester.tap(find.text('Non ora'));
    await tester.pumpAndSettle();
    expect(core.skipped, ['pane']);
    expect(find.text('Potrebbe servirti'), findsNothing);
    expect(nudges.last, isNull, reason: 'nothing left to nudge');
  });

  testWidgets('the first run shows what the app does and where the data is', (
    tester,
  ) async {
    final now = DateTime(2025, 12, 10, 20);
    var seen = 0;
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(FakeCore(now).call, clock: () => now),
        sync: (_, [_]) async {},
        showOnboarding: true,
        onOnboarded: () => seen++,
      ),
    );
    expect(find.text('Benvenuto in Regìa'), findsOneWidget);
    expect(find.textContaining('nessun backup'), findsOneWidget);
    expect(find.textContaining('salute, minori'), findsOneWidget);

    await tester.tap(find.text('Ho capito'));
    await tester.pumpAndSettle();
    expect(seen, 1);
    expect(find.text('Nessuna nota aperta.'), findsOneWidget);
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
        sync: (_, [_]) async => throw StateError('plugin down'),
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
