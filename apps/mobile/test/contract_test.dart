// The Dart client against the real core and a real relay: the only test where the JSON on both sides must agree.
// It needs the host builds of `regia-mobile` and `regia-relay`; REGIA_HOST_BUILD names their folder (the CI gate
// sets it). Without it the test is skipped.
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:regia/regia.dart';

const _key = 'synthetic-create-key-0123456789';
const _port = 8791;

void main() {
  final build = Platform.environment['REGIA_HOST_BUILD'];

  test(
    'every call of the client is understood by the core, and every answer by the client',
    () async {
      final tmp = Directory.systemTemp.createTempSync('regia-contract');
      final relay = await Process.start(
        '$build/regia-relay',
        const [],
        environment: {
          'REGIA_RELAY_CREATE_KEY': _key,
          'REGIA_RELAY_DB': '${tmp.path}/relay.db',
          'REGIA_RELAY_LISTEN': '127.0.0.1:$_port',
        },
      );
      addTearDown(() {
        relay.kill();
        tmp.deleteSync(recursive: true);
      });
      await relay.stderr.first; // "listening on": the port is open.

      // Monday.
      var now = DateTime(2026, 11, 16, 9);
      final regia = Regia.native(
        library: File('$build/libregia_mobile.so').absolute.path,
        clock: () => now,
      );
      // One store is open at a time: a second phone is a second folder.
      void phone(String name) => regia.open('${tmp.path}/$name');
      phone('a');

      // Capture and what the rules read.
      final dated = regia.capture('domani alle 10 chiamare l\'idraulico');
      expect(dated.proposal.kind, 'at');
      expect(dated.proposal.at, DateTime(2026, 11, 17, 10));
      expect(dated.proposal.evidence, isNotNull);
      final day = regia.capture('venerdì portare la carta');
      expect(day.proposal.day, DateTime(2026, 11, 20));
      expect(regia.capture('chiamare Marco').proposal.kind, 'nothing');
      final weekly = regia.capture('ogni lunedì alle 9 bagnare le piante');
      expect((weekly.proposal.every, weekly.proposal.unit), (1, 'week'));
      final dinner = regia.capture('cena da Anna sabato dalle 20 alle 22');
      expect(dinner.appointment?.ends, DateTime(2026, 11, 21, 22));
      expect(dinner.appointment?.everyone, isFalse);
      expect(
        regia.splitNote('compra latte, chiamare il dentista domani alle 9'),
        hasLength(2),
      );
      expect(
        regia.gist([
          (text: 'Gita al parco', height: 40),
          (text: 'venerdì 20 novembre alle 8', height: 20),
        ]),
        contains('Gita'),
      );

      // Confirm, repeat, edit, plan, notices.
      final confirmed = regia.confirm(
        dated.note.id,
        DateTime(2026, 11, 17, 10),
      );
      expect(confirmed.dueConfirmed, isTrue);
      expect(confirmed.mine, isTrue);
      expect(confirmed.due!.toLocal(), DateTime(2026, 11, 17, 10));
      regia.confirm(weekly.note.id, DateTime(2026, 11, 23, 9));
      final repeating = regia.repeat(
        weekly.note.id,
        Repeat(1, 'week', DateTime(2026, 11, 23, 9)),
      );
      expect(repeating.repeat?.unit, 'week');
      expect(
        regia.complete(weekly.note.id).due!.toLocal(),
        DateTime(2026, 11, 30, 9),
      );
      final planned = regia.plan(
        dinner.note.id,
        DateTime(2026, 11, 21, 20),
        ends: DateTime(2026, 11, 21, 22),
        notices: [60],
      );
      expect(planned.appointment?.ends?.toLocal(), DateTime(2026, 11, 21, 22));
      expect(planned.appointment?.family, isFalse);
      expect(planned.notices, [60]);
      expect(regia.setNotices(dinner.note.id, [60, 1440]).notices, [1440, 60]);
      expect(
        regia.edit(dated.note.id, 'chiamare il fabbro').text,
        'chiamare il fabbro',
      );
      expect(regia.original(dated.note.id), contains('idraulico'));
      expect(regia.reminders().map((n) => n.id), contains(dated.note.id));

      // Done, bin and back.
      expect(regia.complete(dated.note.id).done, isTrue);
      expect(regia.done().first.doneAt, isNotNull);
      expect(regia.reopen(regia.done().first).done, isFalse);
      regia.cancel(day.note.id);
      expect(regia.bin().single.id, day.note.id);
      regia.emptyBin();
      final asked = regia.ask('cosa ho domani?');
      expect(asked.found.single.note.id, dated.note.id);
      expect(asked.found.single.at, DateTime(2026, 11, 17, 10));
      expect(asked.from, DateTime(2026, 11, 17));
      expect(asked.reading, isNotEmpty);
      expect(
        () => regia.cancel('00000000-0000-7000-8000-000000000000'),
        throwsA(isA<RegiaError>().having((e) => e.kind, 'kind', 'not_found')),
      );

      // Shopping and habits.
      expect(regia.splitItems('latte, pane e uova'), ['latte', 'pane', 'uova']);
      final shopping = regia.capture('compra le mele');
      expect(shopping.items, isNotEmpty);
      expect(regia.fileToList(shopping.note.id, shopping.items!), hasLength(1));
      for (var week = 0; week < 3; week++) {
        for (final item in regia.addItems(['latte', 'pane'])) {
          regia.bought(item.id);
        }
        now = now.add(const Duration(days: 7));
      }
      final due = regia.suggestions();
      expect(due.map((s) => s.text), unorderedEquals(['latte', 'pane']));
      expect((due.first.everyDays, due.first.trips), (7, 3));
      expect(regia.nextSuggestion(), isNotNull);
      final [latte, pane] = [
        for (final name in ['latte', 'pane'])
          due.firstWhere((s) => s.text == name),
      ];
      expect(regia.acceptSuggestion(latte.key).text, 'latte');
      regia.skipSuggestion(pane.key);
      expect(regia.suggestions(), isEmpty);
      expect(
        regia.list().map((n) => n.text),
        unorderedEquals(['latte', 'mele']),
      );

      // Backup into an empty store.
      expect(regia.backupStatus().setUp, isFalse);
      final code = regia.backupSetup();
      regia.backupConfirm(code);
      final file = '${tmp.path}/backup.regia';
      regia.backupTo(file);
      regia.backupSaved();
      expect(regia.backupStatus().confirmed, isTrue);
      expect(regia.backupStatus().last, isNotNull);
      phone('restored');
      regia.restore(file, code);
      expect(regia.notes().map((n) => n.id), contains(dated.note.id));

      // The family: two phones through the relay.
      phone('a');
      expect(regia.family(), isNull);
      await regia.createFamily('http://127.0.0.1:$_port', _key, 'Luca');
      final invite = await regia.invite();
      phone('b');
      final shown = await regia.joinFamily(invite);
      expect(regia.family()!.waiting, isTrue);
      expect(regia.family()!.code, shown);
      phone('a');
      final joiner = (await regia.pendingMembers()).single;
      expect(joiner.code, shown);
      await regia.approveMember(joiner.device, 'Anna');
      final anna = regia.family()!.others.single;
      expect(anna.name, 'Anna');

      final task = regia.capture('domani alle 18 ritirare il pacco');
      final soon = now.add(const Duration(days: 1));
      final given = regia.assign(task.note.id, anna.person, soon);
      expect(given.assignedTo, 'Anna');
      expect(given.mine, isFalse);
      final party = regia.capture('festa sabato alle 16');
      regia.plan(
        party.note.id,
        now.add(const Duration(days: 5)),
        who: 'family',
      );
      regia.addItems(['uova']);
      await regia.syncFamily();
      expect(regia.family()!.lastSync, isNotNull);

      phone('b');
      final report = await regia.syncFamily();
      expect(report.assigned.single.id, task.note.id);
      expect(report.planned.single.note.id, party.note.id);
      expect(report.planned.single.moved, isFalse);
      expect(report.added.single, (text: 'uova', by: 'Luca'));
      expect(regia.list().map((n) => n.text), containsAll(['latte', 'uova']));
      expect(report.news, contains('Luca'));
      regia.complete(task.note.id);
      await regia.syncFamily();
      phone('a');
      final back = await regia.syncFamily();
      expect(back.closed.single.by, 'Anna');
      expect(back.closed.single.done, isTrue);
      expect(back.conflicts, isEmpty);

      await regia.manageMember(anna.device, admin: true);
      expect(regia.family()!.others.single.admin, isTrue);
      await regia.manageMember(anna.device, admin: false);
      await regia.removeMember(anna.device);
      phone('b');
      expect((await regia.syncFamily()).removed, isTrue);
      regia.leaveFamily();
      expect(regia.family(), isNull);
      phone('a');
      await regia.deleteFamily();
      expect(regia.family(), isNull);
    },
    skip: build == null ? 'REGIA_HOST_BUILD is not set' : false,
  );
}
