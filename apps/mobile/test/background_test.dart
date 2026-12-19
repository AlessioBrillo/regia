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
  Core({this.family = true, this.offline = false});
  final bool family;
  final bool offline;
  final ops = <String>[];

  String call(String request) {
    final op = (jsonDecode(request) as Map<String, dynamic>)['op'] as String;
    ops.add(op);
    Object? ok;
    switch (op) {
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
