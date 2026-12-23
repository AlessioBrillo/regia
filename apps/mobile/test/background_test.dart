// What runs with the app closed: the periodic family sync and the shop-side notice. Pure functions over `Regia`,
// so a fake core is enough; the plugins (WorkManager, geofences) are thin and are tried on a phone (HT-14).
import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:regia/background.dart';
import 'package:regia/regia.dart';
import 'package:regia/reminders.dart';

Note item(String text) => Note(
  id: text,
  text: text,
  due: null,
  dueConfirmed: false,
  notificationId: 1,
);

/// A core that records the ops it is asked and answers a family and a sync.
class Core {
  Core({this.family = true, this.offline = false, this.refuse, this.weekly});

  /// How the note repeats, as the core writes it.
  final Map<String, Object>? weekly;

  /// The error kind `complete` and `confirm` answer, if any.
  final String? refuse;
  Map<String, dynamic>? last;
  final bool family;
  final bool offline;
  final ops = <String>[];

  String call(String request) {
    final op = (jsonDecode(request) as Map<String, dynamic>)['op'] as String;
    ops.add(op);
    Object? ok;
    switch (op) {
      case 'notes':
        ok = [
          {
            'id': 'n1',
            'text': 'x',
            'due': '2025-12-10T09:00:00',
            'due_confirmed': true,
            'notification_id': 1,
            'repeat': weekly,
          },
        ];
      case 'complete':
      case 'confirm':
        if (refuse != null) {
          return jsonEncode({
            'error': {'kind': refuse, 'message': ''},
          });
        }
        last = jsonDecode(request) as Map<String, dynamic>;
        ok = {
          'id': 'n1',
          'text': 'x',
          'status': 'open',
          'due': null,
          'due_confirmed': true,
          'notification_id': 1,
        };
      case 'family':
        ok = family
            ? {
                'admin': true,
                'waiting': false,
                'code': null,
                'removed': false,
                'members': [
                  {'device': 'd0', 'person': 'p0', 'name': 'Mamma', 'me': true},
                ],
                'unsent': 0,
                'last_sync': null,
              }
            : null;
      case 'sync':
        if (offline) {
          return jsonEncode({
            'error': {'kind': 'offline', 'message': 'relay down'},
          });
        }
        ok = {
          'added': [
            {'text': 'latte', 'by': 'Papà'},
          ],
          'assigned': <Object>[],
          'closed': <Object>[],
          'conflicts': <Object>[],
          'waiting': false,
          'removed': false,
        };
      case 'reminders':
      case 'list':
        ok = <Object>[];
      case 'next_suggestion':
        ok = {'on': null};
    }
    return jsonEncode({'ok': ok});
  }
}

void main() {
  test('syncs the family, reschedules and reports what is new', () async {
    final core = Core();
    var scheduled = 0;
    final news = await backgroundSync(
      Regia(core.call),
      (due, [Nudge? n]) async => scheduled++,
    );
    expect(news, 'Papà ha aggiunto una cosa alla spesa.');
    expect(scheduled, 1);
    expect(core.ops, containsAllInOrder(['family', 'sync', 'reminders']));
  });

  test('without a family it does not touch the network', () async {
    final core = Core(family: false);
    var scheduled = 0;
    final news = await backgroundSync(
      Regia(core.call),
      (due, [Nudge? n]) async => scheduled++,
    );
    expect(news, isNull);
    expect(scheduled, 1);
    expect(core.ops, isNot(contains('sync')));
  });

  test('offline is silent and reminders are still rescheduled', () async {
    final core = Core(offline: true);
    var scheduled = 0;
    final news = await backgroundSync(
      Regia(core.call),
      (due, [Nudge? n]) async => scheduled++,
    );
    expect(news, isNull);
    expect(scheduled, 1);
  });

  group('the buttons of a reminder', () {
    Future<String?> press(Core core, String? action) => reminderAction(
      Regia(core.call, clock: () => DateTime(2025, 12, 10, 20)),
      action,
      'n1',
      (due, [Nudge? n]) async => core.ops.add('schedule'),
    );

    test('"Fatto" closes the note, then its alarm, then the family', () async {
      final core = Core();
      expect(
        await press(core, doneAction),
        'Papà ha aggiunto una cosa alla spesa.',
      );
      expect(core.last!['id'], 'n1');
      expect(
        core.ops,
        containsAllInOrder(['complete', 'schedule', 'sync', 'schedule']),
      );
    });

    test('"Fatto" moves a note that repeats to its next time', () async {
      final core = Core(
        family: false,
        weekly: {
          'every': 1,
          'unit': 'week',
          'from': '2025-12-10T09:00:00+01:00',
        },
      );
      await press(core, doneAction);
      expect(core.last!['next'], startsWith('2025-12-17T09:00:00'));
    });

    test(
      '"Tra un\'ora" moves the reminder and stays off the network',
      () async {
        final core = Core(family: false);
        expect(await press(core, laterAction), isNull);
        expect(core.last!['op'], 'confirm');
        expect(core.last!['due'], startsWith('2025-12-10T21:00:00'));
        expect(core.ops, isNot(contains('sync')));
      },
    );

    test('a note already closed is no news, a failed save is', () async {
      final gone = Core(family: false, refuse: 'not_found');
      expect(await press(gone, doneAction), isNull);
      final broken = Core(family: false, refuse: 'storage');
      expect(
        await press(broken, doneAction),
        'Non ho salvato la scelta: apri Regìa.',
      );
    });

    test('anything else does nothing', () async {
      final core = Core();
      expect(await press(core, null), isNull);
      expect(core.ops, isEmpty);
    });
  });

  group('nearbyText', () {
    test('says nothing for an empty list', () {
      expect(nearbyText('Esselunga', []), isNull);
    });

    test('names up to three things, then counts the rest', () {
      expect(
        nearbyText('Esselunga', [item('latte')]),
        'Sei vicino a «Esselunga»: in lista latte.',
      );
      expect(
        nearbyText('Coop', [item('latte'), item('pane')]),
        'Sei vicino a «Coop»: in lista latte e pane.',
      );
      expect(
        nearbyText('Coop', [for (final t in 'abcde'.split('')) item(t)]),
        'Sei vicino a «Coop»: in lista a, b, c e altre 2.',
      );
    });
  });

  test('a place id carries its name and nothing else', () {
    expect(placeName(placeId('Esselunga')), 'Esselunga');
    expect(placeName('other'), isNull);
  });
}
