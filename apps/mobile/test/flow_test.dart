// The note -> proposal -> confirmation -> scheduled reminder flow and the shopping list, against a fake core that
// answers like regia-mobile.
import 'dart:async';
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:regia/main.dart';
import 'package:regia/places.dart';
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

  /// Closed notes and items, for `reopen` and `done`.
  final gone = <Map<String, Object?>>[];

  /// The family, or null without one; what the next sync brings.
  Map<String, Object?>? family;
  bool refuseKey = false;
  var added = <Map<String, Object?>>[];
  var closed = <Map<String, Object?>>[];
  bool outdated = false;

  /// The first words of the notes that were corrected.
  final original = <String, String>{};
  final assigned = <String>[];

  /// The `plan` requests, in order.
  final planned = <Map<String, dynamic>>[];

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
        if (text.contains('guasto')) {
          return jsonEncode({
            'error': {'kind': 'storage', 'message': ''},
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
            'proposal': text.contains('venerdì')
                ? {'kind': 'day', 'day': '2025-12-12', 'evidence': 'venerdì'}
                : {'kind': 'nothing'},
            'items': ['latte', 'pane'],
          };
          break;
        }
        if (text.contains('ogni lunedì alle 9')) {
          final note = <String, Object?>{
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
            'proposal': {
              'kind': 'at',
              'at': '2025-12-15T09:00:00+01:00',
              'evidence': 'lunedì alle 9',
            },
            'repeat': {'every': 1, 'unit': 'week', 'evidence': 'ogni lunedì'},
          };
          break;
        }
        // A day without a time, or a repetition: nothing is dated until the person chooses.
        final open = switch (text) {
          _ when text.contains('ogni') => {
            'kind': 'ask',
            'reason': 'recurring',
          },
          _ when text.contains('giovedì alle 5') => {
            'kind': 'ask',
            'reason': 'am or pm',
            'day': '2025-12-11',
          },
          _ when text.contains('il 15') => {
            'kind': 'at',
            'at': '2025-12-15T10:00:00+01:00',
            'evidence': '15 alle 10',
            'chosen': 'month',
          },
          _ when text.contains('venerdì') => {
            'kind': 'day',
            'day': '2025-12-12',
            'evidence': 'venerdì',
          },
          _ when text.contains('oggi') => {
            'kind': 'day',
            'day': '2025-12-10',
            'evidence': 'oggi',
          },
          _ => null,
        };
        if (open != null) {
          final note = {
            'id': 'n${notes.length}',
            'text': text,
            'status': 'open',
            'due': null,
            'due_confirmed': false,
            'notification_id': notes.length + 1,
          };
          notes.add(note);
          ok = {'note': note, 'proposal': open};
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
          if (text.contains('Riunione'))
            'appointment': {
              'ends': rfc3339(at.add(const Duration(hours: 1))),
              'everyone': text.contains('tutti'),
            },
        };
      case 'plan':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        planned.add(r);
        note['due'] = r['starts'];
        note['due_confirmed'] = true;
        note['appointment'] = {'ends': r['ends'], 'family': r['who'] != null};
        note['notices'] = r['notices'];
        ok = note;
      case 'notices':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        note['notices'] = r['notices'];
        ok = note;
      case 'confirm':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        note['due'] = r['due'];
        note['due_confirmed'] = true;
        ok = note;
      case 'repeat':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        note['repeat'] = r['repeat'];
        ok = note;
      case 'complete':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        if (r['next'] != null) {
          note['due'] = r['next'];
          ok = note;
          break;
        }
        notes.remove(note);
        ok = {...note, 'status': 'done'};
        gone.insert(0, note);
      case 'cancel':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        notes.remove(note);
        gone.insert(0, note);
        ok = {...note, 'status': 'cancelled'};
      case 'reopen' when r['due'] != null:
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        note['due'] = r['due'];
        ok = note;
      case 'reopen':
        final back = gone.firstWhere((n) => n['id'] == r['id']);
        gone.remove(back);
        ('${back['id']}'.startsWith('i') ? shop : notes).add(back);
        ok = back;
      case 'edit':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        original[r['id'] as String] = note['text'] as String;
        note['text'] = r['text'];
        ok = note;
      case 'gist':
        final lines = (r['lines'] as List).cast<List<dynamic>>();
        ok = lines.any((l) => '${l[0]}'.contains('alle'))
            ? 'Riunione domani alle 10'
            : null;
      case 'ask':
        ok = {
          'found': [
            for (final n in notes) {'note': n, 'at': '2025-12-11 10:00:00.0'},
          ],
          'loose': false,
          'what': 'open',
          'mine': true,
          'member': null,
          'from': '2025-12-11 0:00:00.0',
          'to': '2025-12-12 0:00:00.0',
        };
      case 'original':
        ok = original[r['id']];
      case 'bin':
        ok = [
          for (final n in gone) {...n, 'done_at': rfc3339(now)},
        ];
      case 'manage_member':
        for (final m in (family!['members'] as List).cast<Map>()) {
          if (m['device'] == r['device']) m['admin'] = r['admin'];
        }
      case 'done':
        ok = [
          for (final n in gone) {...n, 'done_at': rfc3339(now)},
        ];
      case 'notes':
        ok = notes;
      case 'reminders':
        ok = notes.where((n) => n['due_confirmed'] == true).toList();
      case 'list':
        ok = shop;
      case 'split_note':
        final names = [
          for (final m in (family?['members'] as List? ?? const []))
            if ((m as Map)['me'] != true) m['name'] as String,
        ];
        ok = [
          for (final t in (r['text'] as String).split(', '))
            {
              'text': t,
              'assignee': names.any(t.contains)
                  ? {
                      'person': 'p${names.indexWhere(t.contains) + 1}',
                      'name': names.firstWhere(t.contains),
                      'evidence': names.firstWhere(t.contains),
                    }
                  : null,
            },
        ];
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
        gone.insert(0, item);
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
      case 'family':
        ok = family;
      case 'create_family' when refuseKey:
        return jsonEncode({
          'error': {'kind': 'removed', 'message': ''},
        });
      case 'create_family':
        family = familyOf(['${r['name']}']);
      case 'delete_family':
        family = null;
      case 'assign':
        final note = notes.firstWhere((n) => n['id'] == r['id']);
        note['due'] = r['due'];
        note['due_confirmed'] = true;
        final to = (family!['members'] as List)
            .cast<Map<String, Object?>>()
            .firstWhere((m) => m['person'] == r['person']);
        note['mine'] = to['me'];
        note['assigned_to'] = to['name'];
        assigned.add(r['person'] as String);
        ok = note;
      case 'sync':
        ok = {
          'added': added,
          'assigned': <Object>[],
          'closed': closed,
          'conflicts': <Object>[],
          'waiting': false,
          'removed': false,
          'outdated': outdated,
        };
        added = [];
        closed = [];
    }
    return jsonEncode({'ok': ok});
  }
}

/// A family where the first name is this phone's, which manages it.
Map<String, Object?> familyOf(List<String> names) => {
  'admin': true,
  'waiting': false,
  'code': null,
  'removed': false,
  'members': [
    for (var i = 0; i < names.length; i++)
      {
        'device': 'd$i',
        'person': 'p$i',
        'name': names[i],
        'me': i == 0,
        'admin': i == 0,
      },
  ],
  'unsent': 0,
  'last_sync': null,
};

Future<void> pumpApp(WidgetTester tester, FakeCore core) async {
  await tester.pumpWidget(
    RegiaApp(
      regia: Regia(core.call, clock: () => core.now),
      sync: (due, [_]) async {},
    ),
  );
  await tester.pumpAndSettle();
}

void main() {
  Future<List<bool>> planned(WidgetTester tester, FakeCore core) async {
    final asked = <bool>[];
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => core.now),
        sync: (due, [_]) async {},
        planSync: (inFamily) async => asked.add(inFamily),
      ),
    );
    await tester.pumpAndSettle();
    return asked;
  }

  testWidgets('the background sync is asked once, on in a family', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Mamma']);
    expect(await planned(tester, core), [true]);
  });

  testWidgets('a newer app in the family asks for an update', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Mamma'])
      ..outdated = true;
    await pumpApp(tester, core);
    expect(find.textContaining('Aggiorna Regìa'), findsOneWidget);
  });

  testWidgets('the background sync is off without a family', (tester) async {
    expect(await planned(tester, FakeCore(DateTime(2025, 12, 10, 20))), [
      false,
    ]);
  });

  testWidgets('a failing background job does not break the app', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => core.now),
        sync: (due, [_]) async {},
        planSync: (_) async => throw StateError('job refused'),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('Oggi'), findsOneWidget);
  });

  testWidgets('the shopping tab offers the saved places', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => core.now),
        sync: (due, [_]) async {},
        places: PlaceStore(
          names: () async => ['Coop'],
          addHere: (_) async {},
          remove: (_) async {},
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Spesa'));
    await tester.pumpAndSettle();
    expect(find.text('La lista della spesa è vuota.'), findsOneWidget);
    expect(find.text('Luoghi della spesa'), findsOneWidget);
    expect(find.text('Coop'), findsOneWidget);
  });

  testWidgets('creating a family turns the tab into its member list', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await tester.tap(find.text('Famiglia'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Crea la famiglia'));
    await tester.pumpAndSettle();
    expect(find.textContaining('saranno visibili'), findsOneWidget);
    final fields = find.byType(TextField);
    await tester.enterText(fields.at(0), 'https://casa.example');
    await tester.enterText(fields.at(1), 'chiave');
    await tester.enterText(fields.at(2), 'Papà');
    await tester.tap(find.text('Crea'));
    await tester.pumpAndSettle();
    expect(find.text('Papà (tu)'), findsOneWidget);
    expect(find.text('Invita'), findsOneWidget);
  });

  testWidgets('who manages the family deletes it only after a clear warning', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Papà', 'Mamma']);
    await pumpApp(tester, core);
    await tester.tap(find.text('Famiglia'));
    await tester.pumpAndSettle();
    final delete = find.text('Elimina la famiglia');
    await tester.ensureVisible(delete);
    await tester.pumpAndSettle();
    await tester.tap(delete);
    await tester.pumpAndSettle();
    expect(find.textContaining('Non si può annullare'), findsOneWidget);
    await tester.tap(find.text('Annulla'));
    await tester.pumpAndSettle();
    expect(core.family, isNotNull);
    await tester.tap(delete);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Elimina'));
    await tester.pumpAndSettle();
    expect(core.family, isNull);
    expect(find.text('Crea la famiglia'), findsOneWidget);

    core.family = {
      ...familyOf(['Mamma', 'Papà']),
      'admin': false,
    };
    await pumpApp(tester, core);
    expect(delete, findsNothing);
  });

  testWidgets('a reminder can be given to another member', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Papà', 'Mamma']);
    await pumpApp(tester, core);
    await tester.enterText(find.byType(TextField), 'Ritirare il pacco');
    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(find.text('Per chi è?'), findsOneWidget);
    await tester.tap(find.text('Mamma'));
    await tester.pumpAndSettle();
    expect(core.assigned, ['p1']);
    expect(find.textContaining('per Mamma'), findsOneWidget);
    expect(find.byIcon(Icons.notifications_active), findsNothing);
  });

  testWidgets('giving something due within the hour says it may arrive late', (
    tester,
  ) async {
    // "il 15" is read as the 15th at 10:00, half an hour away.
    final core = FakeCore(DateTime(2025, 12, 15, 9, 30))
      ..family = familyOf(['Papà', 'Mamma']);
    await pumpApp(tester, core);
    await tester.enterText(find.byType(TextField), 'Ritirare il pacco il 15');
    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Mamma'));
    await tester.pumpAndSettle();
    expect(core.assigned, ['p1']);
    expect(find.textContaining('potrebbe non riceverlo'), findsOneWidget);
    await tester.tap(find.text('Va bene'));
    await tester.pumpAndSettle();
    expect(find.textContaining('potrebbe non riceverlo'), findsNothing);
  });

  testWidgets('what the others added is told when the app opens', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Mamma', 'Papà'])
      ..added = [
        {'text': 'latte', 'by': 'Papà'},
        {'text': 'pane', 'by': 'Papà'},
      ];
    await pumpApp(tester, core);
    expect(find.text('Papà ha aggiunto 2 cose alla spesa.'), findsOneWidget);
  });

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
    expect(find.text('Niente da ricordare.'), findsOneWidget);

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
    expect(find.text('Niente da ricordare.'), findsOneWidget);
    expect(scheduled.last, isEmpty);
  });

  testWidgets('one sentence with several things is confirmed together', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Io', 'Marco']);
    await pumpApp(tester, core);
    await tester.enterText(
      find.byType(TextField),
      'Chiamare il dentista domani alle 10, Comprare latte e pane',
    );
    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
    expect(find.text('Ho letto 2 cose'), findsOneWidget);
    expect(find.text('Spesa: latte, pane'), findsOneWidget);
    expect(core.shop, isEmpty, reason: 'nothing is listed before Conferma');

    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(core.shop.map((i) => i['text']), ['latte', 'pane']);
    expect(core.notes.where((n) => n['due_confirmed'] == true), hasLength(1));
  });

  Future<void> say(WidgetTester tester, String text) async {
    await tester.enterText(find.byType(TextField), text);
    await tester.tap(find.byIcon(Icons.send));
    await tester.pumpAndSettle();
  }

  testWidgets('what could not be saved stays in the field', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    String field() =>
        tester.widget<TextField>(find.byType(TextField)).controller!.text;

    await say(tester, 'primo guasto, secondo guasto');
    expect(field(), 'primo guasto\nsecondo guasto');
    expect(core.notes, isEmpty);

    await say(tester, 'Chiamare Anna domani alle 10, poi il guasto');
    expect(core.notes, hasLength(1));
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(
      field(),
      'poi il guasto',
      reason: 'the saved part is not said twice',
    );
  });

  testWidgets('reminders are planned before the permission page opens', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    final left = Completer<void>();
    var planned = 0, asked = 0;
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => core.now),
        sync: (due, [_]) async => planned = due.length,
        // The person never comes back from the system settings.
        askExact: () {
          asked++;
          return left.future;
        },
      ),
    );
    await say(tester, 'Chiamare Anna domani alle 10');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect([planned, asked], [1, 1]);

    await say(tester, 'Chiamare Luca domani alle 10, Comprare latte e pane');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect([planned, asked], [2, 2]);
    expect(core.shop, hasLength(2), reason: 'no part waits for the settings');
  });

  testWidgets('something to buy by a day is proposed as a reminder first', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Comprare latte e pane entro venerdì');
    expect(find.textContaining('Ho letto: «venerdì»'), findsOneWidget);

    await tester.tap(find.widgetWithText(FilledButton, 'Promemoria'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(core.shop, isEmpty);
    expect(core.notes.single['due'], startsWith('2025-12-12T09:00:00'));

    await say(tester, 'Comprare latte e pane entro venerdì');
    await tester.tap(find.text('Aggiungi alla spesa'));
    await tester.pumpAndSettle();
    expect(core.shop, hasLength(2));
  });

  testWidgets('a part to buy by a day keeps the day, or says it is dropped', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    const text = 'Chiamare Anna domani alle 10, Comprare latte entro venerdì';
    await say(tester, text);
    expect(find.textContaining('ora scelta da Regìa'), findsOneWidget);
    await tester.tap(find.text('Alla spesa'));
    await tester.pumpAndSettle();
    expect(find.text('Spesa: latte, pane, senza la data'), findsOneWidget);
    await tester.tap(find.text('Promemoria'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(core.shop, isEmpty);
    expect(core.notes.where((n) => n['due_confirmed'] == true), hasLength(2));
  });

  testWidgets('a day without a time reaches the member it names in one tap', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Io', 'Marco']);
    await pumpApp(tester, core);
    await say(
      tester,
      "Chiamare l'idraulico domani alle 10, Comprare latte e pane, Marco ritira il pacco venerdì",
    );
    expect(find.text('Ho letto 3 cose'), findsOneWidget);
    expect(
      find.text('Promemoria ven 12 dic, 09:00 (ora scelta da Regìa) per Marco'),
      findsOneWidget,
    );
    expect(core.assigned, isEmpty, reason: 'nothing is sent before Conferma');

    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(core.assigned, ['p1']);
    expect(core.shop, hasLength(2));
    final given = core.notes.firstWhere((n) => n['mine'] == false);
    expect(given['text'], 'Marco ritira il pacco venerdì');
    expect(given['due'], startsWith('2025-12-12T09:00:00'));
  });

  testWidgets('time and person of a part can be changed before confirming', (
    tester,
  ) async {
    // The pickers use the real clock, so the day has to be ahead of it.
    final now = DateTime.now();
    final core = FakeCore(now)..family = familyOf(['Io', 'Marco', 'Anna']);
    await pumpApp(tester, core);
    await say(
      tester,
      'Marco porta la carta ogni lunedì, Comprare latte e pane',
    );
    expect(find.textContaining('Si ripete'), findsOneWidget);

    await tester.tap(find.text('Marco porta la carta ogni lunedì').last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Anna'));
    await tester.pumpAndSettle();
    expect(find.textContaining('per Anna'), findsOneWidget);
    expect(find.textContaining('ora scelta da Regìa'), findsNothing);

    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(core.assigned, ['p2']);
  });

  testWidgets('a single note proposes the member it names', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Io', 'Marco']);
    await pumpApp(tester, core);
    await say(tester, 'Marco ritira il pacco venerdì');
    expect(find.text('Ricordo a Marco ven 12 dic, 09:00?'), findsOneWidget);
    expect(
      find.text('Ho letto: «venerdì», ora scelta da Regìa'),
      findsOneWidget,
    );
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(find.text('Per chi è?'), findsNothing);
    expect(core.assigned, ['p1']);
  });

  testWidgets('"Per me" takes back what someone else had to do', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Io', 'Marco']);
    await pumpApp(tester, core);
    await say(tester, 'Marco ritira il pacco venerdì');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(find.textContaining('per Marco'), findsOneWidget);

    await tester.tap(find.text('Marco ritira il pacco venerdì'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cambia promemoria'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Per me'));
    await tester.pumpAndSettle();
    expect(core.assigned, ['p1', 'p0'], reason: 'the other phone must know');
    expect(find.textContaining('per te'), findsOneWidget);
  });

  testWidgets('an appointment is proposed, shared only when said, and shown', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Io', 'Marco']);
    await pumpApp(tester, core);
    await say(tester, 'Riunione domani alle 10');
    expect(find.text('gio 11 dic, 10:00–11:00'), findsOneWidget);
    expect(find.text('Solo per me'), findsOneWidget);
    expect(find.text('Avviso: 1 ora prima'), findsOneWidget);
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(core.planned.single['who'], null);
    expect(core.planned.single['notices'], [60]);
    expect(core.assigned, isEmpty);

    await say(tester, 'Riunione di tutti domani alle 10');
    expect(find.text('Tutta la famiglia'), findsOneWidget);
    expect(
      find.text('Si sovrappone a «Riunione domani alle 10», gio 11 dic, 10:00'),
      findsOneWidget,
    );
    await tester.tap(find.text('Tutta la famiglia'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Per Marco, lo vede la famiglia'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(core.planned.last['who'], 'p1');
    expect(find.byIcon(Icons.event), findsNWidgets(2));

    await tester.tap(find.text('Agenda'));
    await tester.pumpAndSettle();
    expect(find.text('Oggi, mer 10 dic'), findsOneWidget);
    expect(find.text('Riunione domani alle 10'), findsOneWidget);
    await tester.tap(find.byTooltip('Settimana successiva'));
    await tester.pumpAndSettle();
    expect(find.text('Riunione domani alle 10'), findsNothing);
  });

  testWidgets('an appointment can be a reminder instead', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Riunione domani alle 10');
    expect(find.text('Solo per me'), findsNothing, reason: 'no family');
    await tester.tap(find.text('È un promemoria'));
    await tester.pumpAndSettle();
    expect(find.text('Ti ricordo gio 11 dic, 10:00?'), findsOneWidget);
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(core.planned, isEmpty);
    expect(core.notes.single['due_confirmed'], true);
  });

  testWidgets('a reminder can be announced before', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Chiamare il dentista domani alle 10');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Chiamare il dentista domani alle 10'));
    await tester.pumpAndSettle();
    await tester.tap(find.text("Avviso: all'ora esatta"));
    await tester.pumpAndSettle();
    await tester.tap(find.text('30 minuti prima'));
    await tester.tap(find.text("all'ora esatta"));
    await tester.pumpAndSettle();
    await tester.ensureVisible(find.text('Va bene'));
    await tester.tap(find.text('Va bene'));
    await tester.pumpAndSettle();
    expect(core.notes.single['notices'], [30]);
  });

  testWidgets('a question is answered with notes and says how it was read', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Dentista domani alle 10');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Chiedi o cerca'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'Cosa ho domani?');
    await tester.testTextInput.receiveAction(TextInputAction.search);
    await tester.pumpAndSettle();
    expect(find.text('Una cosa'), findsOneWidget);
    expect(find.text('Note e impegni, gio 11 dic, per te'), findsOneWidget);
    expect(find.text('gio 11 dic, 10:00'), findsOneWidget);
    // The note opens from here like from the home page.
    await tester.tap(find.text('Dentista domani alle 10'));
    await tester.pumpAndSettle();
    expect(find.text('Fatto'), findsOneWidget);
  });

  testWidgets('a second adult can manage the family, and no third', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Io', 'Anna', 'Marco']);
    await pumpApp(tester, core);
    await tester.tap(find.text('Famiglia'));
    await tester.pumpAndSettle();
    expect(find.text('Gestisci solo tu'), findsOneWidget);
    await tester.tap(find.byTooltip('Fai gestire anche a Anna'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Sì'));
    await tester.pumpAndSettle();
    expect(find.text('Gestisce la famiglia'), findsNWidgets(2));
    expect(find.text('Gestisci solo tu'), findsNothing);
    expect(find.byTooltip('Fai gestire anche a Marco'), findsNothing);
    expect(find.byTooltip('Togli la gestione a Anna'), findsOneWidget);
  });

  testWidgets('a discarded note is in the bin and comes back', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Dentista domani alle 10');
    await tester.tap(find.text('Elimina nota'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cestino'));
    await tester.pumpAndSettle();
    expect(find.textContaining('Dopo 30 giorni'), findsOneWidget);
    await tester.tap(find.text('Ripristina'));
    await tester.pumpAndSettle();
    expect(core.notes, hasLength(1));
  });

  testWidgets('a repetition the rules cannot say is asked', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Portare fuori il cane ogni giorno tranne la domenica');
    expect(find.text('Si ripete'), findsOneWidget);
    expect(find.text('Scegli quando'), findsOneWidget);
  });

  testWidgets('a weekly note moves to the next week when done, and back', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Portare fuori la carta ogni lunedì alle 9');
    expect(
      find.text('Ti ricordo ogni lunedì, dal lun 15 dic, 09:00?'),
      findsOneWidget,
    );
    expect(find.text('Ho letto: «ogni lunedì»'), findsOneWidget);
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(find.text('lun 15 dic, 09:00 · ogni lunedì'), findsOneWidget);

    // Done ahead of time: the next one is a week after it, not the same Monday.
    await tester.tap(find.byType(Checkbox));
    await tester.pumpAndSettle();
    expect(find.text('lun 22 dic, 09:00 · ogni lunedì'), findsOneWidget);
    expect(
      find.textContaining('Prossima volta: lun 22 dic, 09:00'),
      findsOneWidget,
    );
    await tester.tap(find.text('Annulla'));
    await tester.pumpAndSettle();
    expect(find.text('lun 15 dic, 09:00 · ogni lunedì'), findsOneWidget);

    await tester.tap(find.text('lun 15 dic, 09:00 · ogni lunedì'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Ripeti'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('mai'));
    await tester.pumpAndSettle();
    expect(find.text('lun 15 dic, 09:00'), findsOneWidget);
  });

  test('a series keeps its day and time, whatever happens in between', () {
    final monthly = Repeat(1, 'month', DateTime(2026, 1, 31, 9));
    expect(monthly.after(DateTime(2026, 2)), DateTime(2026, 2, 28, 9));
    expect(monthly.after(DateTime(2026, 3)), DateTime(2026, 3, 31, 9));
    final leap = Repeat(1, 'year', DateTime(2028, 2, 29, 9));
    expect(leap.after(DateTime(2028, 3)), DateTime(2029, 2, 28, 9));
    final fortnight = Repeat(2, 'week', DateTime(2026, 3, 23, 9));
    // Across the start of summer time it is still 9 on the clock.
    expect(fortnight.after(DateTime(2026, 3, 24)), DateTime(2026, 4, 6, 9));
    expect(fortnight.label, 'ogni 2 settimane');
    final daily = Repeat(1, 'day', DateTime(2026, 1, 1, 8));
    expect(daily.after(DateTime(2026, 1, 1, 8)), DateTime(2026, 1, 2, 8));
  });

  test('a late turn does not silence the next ones', () {
    final now = DateTime(2025, 12, 16, 12);
    Note n(DateTime due, Repeat? r) => Note(
      id: 'a',
      text: 'a',
      due: due,
      dueConfirmed: true,
      notificationId: 1,
      repeat: r,
    );
    List<DateTime> rung(Note n) => [
      for (final (at, _) in occasions(n, now)) at,
    ];
    final first = DateTime(2025, 12, 15, 9);
    final weekly = Repeat(1, 'week', first);
    expect(rung(n(first, weekly)), [
      DateTime(2025, 12, 22, 9),
      DateTime(2025, 12, 29, 9),
      DateTime(2026, 1, 5, 9),
    ]);
    // Put off by an hour: that time, then the series as it was.
    expect(rung(n(DateTime(2025, 12, 16, 13), weekly)).take(2), [
      DateTime(2025, 12, 16, 13),
      DateTime(2025, 12, 22, 9),
    ]);
    expect(rung(n(first, null)), isEmpty);
    expect(n(first, weekly).next(now), DateTime(2025, 12, 22, 9));
  });

  testWidgets('what the app chose is said, and a clear day is kept', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Dentista il 15 alle 10');
    expect(
      find.text('Ho letto: «15 alle 10», mese scelto da Regìa'),
      findsOneWidget,
    );
    await tester.tap(find.text('Solo nota'));
    await tester.pumpAndSettle();
    await say(tester, 'Calcetto giovedì alle 5');
    expect(find.textContaining('11 dic: a che ora?'), findsOneWidget);
    expect(Proposal('ask', day: DateTime(2025, 12, 11)).hint?.hour, 9);
  });

  test('a reminder still on its way is not cancelled by a new plan', () {
    final now = DateTime(2025, 12, 16, 12);
    Note n(DateTime due, [Repeat? r]) => Note(
      id: 'a',
      text: 'a',
      due: due,
      dueConfirmed: true,
      notificationId: 7,
      repeat: r,
    );
    // Due a minute ago, delivered late by the system: the app opens or syncs meanwhile.
    final late = n(DateTime(2025, 12, 16, 11, 59));
    final id = occasionId(late, late.due!);
    expect(plan([late], [id], now).cancel, isEmpty);
    expect(plan([late], [id], now).schedule, isEmpty);
    // Moved, done or deleted: the old time is stale.
    expect(plan([n(DateTime(2025, 12, 16, 18))], [id], now).cancel, [id]);
    expect(plan([], [id], now).cancel, [id]);

    // Today's turn of a series nobody has ticked for days is on its way; the next three are planned beside it.
    final daily = n(
      DateTime(2025, 12, 10, 11, 59),
      Repeat(1, 'day', DateTime(2025, 12, 10, 11, 59)),
    );
    final today = occasionId(daily, DateTime(2025, 12, 16, 11, 59));
    final again = plan([daily], [today], now);
    expect(again.cancel, isEmpty);
    expect(again.schedule.map((s) => s.$2.day), [17, 18, 19]);
    expect(again.schedule.map((s) => s.$1), isNot(contains(today)));
  });

  testWidgets('who has reminders is told when they may ring late', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    var allowed = false;
    await tester.pumpWidget(
      RegiaApp(
        regia: Regia(core.call, clock: () => core.now),
        sync: (due, [_]) async {},
        exactAllowed: () async => allowed,
        allowExact: () async => allowed = true,
      ),
    );
    await tester.pumpAndSettle();
    final warning = find.text('I promemoria possono arrivare in ritardo');
    expect(warning, findsNothing, reason: 'nothing to remind yet');
    await say(tester, 'Chiamare il dentista domani alle 10');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    expect(warning, findsOneWidget);
    await tester.tap(warning);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpAndSettle();
    expect(warning, findsNothing);
  });

  testWidgets('a wrong key is said, and nothing has to be typed again', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))..refuseKey = true;
    await pumpApp(tester, core);
    await tester.tap(find.text('Famiglia'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Crea la famiglia'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField).at(1), 'chiave-lunga');
    await tester.tap(find.text('Crea'));
    await tester.pumpAndSettle();
    expect(find.textContaining('non è quella del server'), findsOneWidget);
    await tester.tap(find.text('Crea la famiglia'));
    await tester.pumpAndSettle();
    expect(find.text('chiave-lunga'), findsOneWidget);
  });

  test('a day without a time is proposed at 9, never in the past', () {
    final p = Proposal('day', day: DateTime(2025, 12, 10));
    DateTime? at(int hour, [int minute = 0]) =>
        p.moment(DateTime(2025, 12, 10, hour, minute));
    expect(at(7), DateTime(2025, 12, 10, 9));
    expect(at(9), DateTime(2025, 12, 10, 10));
    expect(at(14, 20), DateTime(2025, 12, 10, 15));
    expect(at(23, 30), isNull, reason: 'no full hour is left today');
    expect(Proposal('nothing').moment(DateTime(2025)), isNull);
  });

  testWidgets('coming back to the app shows what a notification button did', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Chiamare il dentista domani alle 10');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    core.notes.clear();
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpAndSettle();
    expect(find.text('Niente da ricordare.'), findsOneWidget);
  });

  testWidgets('a wrong tick is undone, on the notes and on the list', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    core.shop.add(core._item('latte'));
    await pumpApp(tester, core);
    await say(tester, 'Chiamare il dentista domani alle 10');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    await tester.tap(find.byType(Checkbox));
    await tester.pumpAndSettle();
    expect(core.notes, isEmpty);
    await tester.tap(find.text('Annulla'));
    await tester.pumpAndSettle();
    expect(core.notes, hasLength(1));

    await tester.tap(find.text('Spesa'));
    await tester.pumpAndSettle();
    await tester.tap(find.byType(Checkbox));
    await tester.pumpAndSettle();
    expect(find.text('Comprato: latte'), findsOneWidget);
    await tester.tap(find.text('Annulla'));
    await tester.pumpAndSettle();
    expect(core.shop, hasLength(1));
  });

  testWidgets('the undo does not wait behind older messages', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    for (final text in ['Chiamare Anna', 'Chiamare Luca', 'Chiamare Sara']) {
      await say(tester, '$text domani alle 10');
      await tester.tap(find.text('Conferma'));
      await tester.pumpAndSettle();
    }
    await tester.tap(find.byType(Checkbox).first);
    await tester.pumpAndSettle();
    expect(find.text('Annulla'), findsOneWidget);
  });

  testWidgets('an undo message goes away by itself', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    core.shop.add(core._item('latte'));
    await pumpApp(tester, core);
    await tester.tap(find.text('Spesa'));
    await tester.pumpAndSettle();
    await tester.tap(find.byType(Checkbox));
    await tester.pumpAndSettle();
    await tester.pump(const Duration(seconds: 7));
    await tester.pumpAndSettle();
    expect(find.text('Annulla'), findsNothing);
  });

  testWidgets('the words of a note can be corrected', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Chiamare il dentsta domani alle 10');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Chiamare il dentsta domani alle 10'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Correggi il testo'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextFormField), 'Chiamare il dentista');
    await tester.tap(find.text('Salva'));
    await tester.pumpAndSettle();
    expect(find.text('Chiamare il dentista'), findsOneWidget);
    expect(core.notes.single['due_confirmed'], true);

    await tester.tap(find.text('Chiamare il dentista'));
    await tester.pumpAndSettle();
    expect(
      find.text('Avevi scritto: «Chiamare il dentsta domani alle 10»'),
      findsOneWidget,
    );
  });

  testWidgets('what was done is listed and can be opened again', (
    tester,
  ) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await say(tester, 'Chiamare il dentista domani alle 10');
    await tester.tap(find.text('Conferma'));
    await tester.pumpAndSettle();
    await tester.tap(find.byType(Checkbox));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cose fatte'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Riapri'));
    await tester.pumpAndSettle();
    expect(find.text('Ancora niente.'), findsOneWidget);
    expect(core.notes, hasLength(1));
  });

  testWidgets('an empty home offers a sentence to try', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20));
    await pumpApp(tester, core);
    await tester.tap(find.text('Prova con una frase'));
    await tester.pumpAndSettle();
    expect(find.widgetWithText(TextField, example), findsOneWidget);
    expect(core.notes, isEmpty, reason: 'only sending it stores it');
  });

  test('the home groups notes by day, and apart what others have to do', () {
    final now = DateTime(2025, 12, 10, 20);
    Note n(String text, DateTime? due, {bool mine = true}) => Note(
      id: text,
      text: text,
      due: due,
      dueConfirmed: true,
      notificationId: 1,
      mine: mine,
    );
    final groups = agenda([
      n('a', DateTime(2025, 12, 10, 9)),
      n('b', DateTime(2025, 12, 10, 23, 59)),
      n('c', DateTime(2025, 12, 11)),
      n('d', DateTime(2025, 12, 12)),
      n('e', DateTime(2025, 12, 10, 9), mine: false),
      n('f', null),
    ], now);
    expect(groups.map((k, v) => MapEntry(k, v.single.text)), {
      'In ritardo': 'a',
      'Oggi': 'b',
      'Domani': 'c',
      'Più avanti': 'd',
      'Senza data': 'f',
      'Affidati ad altri': 'e',
    });
    expect(agenda([], now), isEmpty);
  });

  testWidgets('who gave a reminder is told what became of it', (tester) async {
    final core = FakeCore(DateTime(2025, 12, 10, 20))
      ..family = familyOf(['Io', 'Marco'])
      ..closed = [
        {'text': 'Ritirare il pacco', 'by': 'Marco', 'done': true},
        {'text': 'Comprare i francobolli', 'by': 'Marco', 'done': false},
      ];
    await pumpApp(tester, core);
    expect(
      find.text(
        'Marco ha fatto: Ritirare il pacco\nMarco ha tolto: Comprare i francobolli',
      ),
      findsOneWidget,
    );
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
    expect(find.textContaining('backup cifrato'), findsOneWidget);
    expect(
      find.textContaining('Non scrivere referti o diagnosi'),
      findsOneWidget,
    );

    await tester.tap(find.text('Inizia'));
    await tester.pumpAndSettle();
    expect(seen, 1);
    expect(find.text('Niente da ricordare.'), findsOneWidget);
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
