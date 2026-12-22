// The backup page against a fake core: the code is shown once and typed back, the file is saved only when the
// person chose a place, and a restore asks for the code.
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:regia/backup.dart';
import 'package:regia/main.dart';
import 'package:regia/regia.dart';

const _code = 'AGE-SECRET-KEY-PQ-1ABCDEFGHJKLMNPQRSTUVWXYZ';

/// What the core does with the backup, in the few words the page uses.
class FakeBackupCore {
  var setUp = false;
  var confirmed = false;
  String? last;
  var notes = 0;
  final calls = <String>[];

  String call(String request) {
    final r = jsonDecode(request) as Map<String, dynamic>;
    Object? ok;
    switch (r['op']) {
      case 'backup_status':
        ok = {'set_up': setUp, 'confirmed': confirmed, 'last': last};
      case 'backup_setup':
        setUp = true;
        confirmed = false;
        ok = _code;
      case 'backup_confirm':
        final typed = (r['code'] as String).replaceAll(' ', '').toUpperCase();
        if (typed != _code) return _error('backup_code');
        confirmed = true;
      case 'backup_to':
        if (!confirmed) return _error('backup_unconfirmed');
        File(r['path'] as String).writeAsStringSync('sealed');
      case 'backup_saved':
        last = r['now'] as String;
      case 'restore':
        if (notes > 0) return _error('backup_not_empty');
        if ((r['code'] as String) != _code) return _error('backup_code');
        calls.add('restore:${File(r['path'] as String).readAsStringSync()}');
        setUp = true;
        confirmed = true;
        notes = 2;
      default:
        return _error('bad_request');
    }
    return jsonEncode({'ok': ok});
  }

  String _error(String kind) => jsonEncode({
    'error': {'kind': kind, 'message': ''},
  });
}

Future<(FakeBackupCore, List<String>, bool Function())> open(
  WidgetTester tester, {
  bool saves = true,
  Uint8List? picked,
  FakeBackupCore? core,
}) async {
  final fake = core ?? FakeBackupCore();
  final saved = <String>[];
  var changed = 0;
  final dir = Directory.systemTemp.createTempSync('regia-backup-test');
  addTearDown(() => dir.deleteSync(recursive: true));
  final files = BackupFiles(
    save: (name, bytes) async {
      if (saves) saved.add('$name:${utf8.decode(bytes)}');
      return saves;
    },
    pick: () async => picked,
    tempDir: () async => dir.path,
  );
  await tester.pumpWidget(
    MaterialApp(
      home: BackupPage(
        regia: Regia(fake.call, clock: () => DateTime(2026, 12, 22, 10)),
        files: files,
        onChanged: () async => changed++,
      ),
    ),
  );
  await tester.pump();
  return (fake, saved, () => changed > 0);
}

void main() {
  _homeTests();
  test('the code is grouped for reading and the nudge waits two weeks', () {
    expect(groupedCode('ABCDEFGHIJKL'), 'ABCDE FGHIJ KL');
    final now = DateTime(2026, 12, 22);
    BackupStatus s(DateTime? last, {bool confirmed = true}) =>
        BackupStatus(setUp: true, confirmed: confirmed, last: last);
    expect(backupDue(s(null), now), isTrue);
    expect(backupDue(s(DateTime(2026, 12, 10), confirmed: false), now), isTrue);
    expect(backupDue(s(DateTime(2026, 12, 10)), now), isFalse);
    expect(backupDue(s(DateTime(2026, 12, 1)), now), isTrue);
  });

  testWidgets('a backup is only offered after the code is typed back', (
    tester,
  ) async {
    final (fake, saved, changed) = await open(tester);
    expect(find.text('Salva un backup ora'), findsNothing);
    await tester.tap(find.text('Crea il codice di recupero'));
    await tester.pump();
    expect(find.textContaining('AGE-S'), findsOneWidget);
    expect(find.textContaining('una sola volta'), findsOneWidget);

    await tester.enterText(find.byType(TextField), 'AGE-SECRET-KEY-PQ-1WRONG');
    await tester.tap(find.text('Conferma il codice'));
    await tester.pump();
    expect(find.textContaining('Il codice non è corretto'), findsOneWidget);
    expect(fake.confirmed, isFalse);

    await tester.enterText(
      find.byType(TextField),
      groupedCode(_code).toLowerCase(),
    );
    await tester.tap(find.text('Conferma il codice'));
    await tester.pump();
    expect(fake.confirmed, isTrue);
    expect(changed(), isTrue);
    // The code is gone from the screen; the save button is there.
    expect(find.textContaining('AGE-S'), findsNothing);
    expect(find.text('Mai'), findsOneWidget);

    await tester.tap(find.text('Salva un backup ora'));
    await tester.pump();
    expect(
      saved,
      [
        'regia-2026-12-22.backup:sealed',
      ].map((s) => s.replaceFirst('2026-12-22', _today())),
    );
    expect(fake.last, isNotNull);
    expect(find.text('Mai'), findsNothing);
  });

  testWidgets('cancelling the save dialog does not count as a backup', (
    tester,
  ) async {
    final core = FakeBackupCore()
      ..setUp = true
      ..confirmed = true;
    final (fake, saved, _) = await open(tester, saves: false, core: core);
    await tester.tap(find.text('Salva un backup ora'));
    await tester.pump();
    expect(saved, isEmpty);
    expect(fake.last, isNull);
  });

  testWidgets('restore asks for the code and says when it is refused', (
    tester,
  ) async {
    final (fake, _, changed) = await open(
      tester,
      picked: Uint8List.fromList(utf8.encode('file')),
    );
    await tester.tap(find.text('Ripristina da un file'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'hello');
    await tester.tap(find.text('Ripristina').last);
    await tester.pumpAndSettle();
    expect(find.textContaining('Il codice non è corretto'), findsOneWidget);
    expect(fake.notes, 0);

    await tester.tap(find.text('Ripristina da un file'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), _code);
    await tester.tap(find.text('Ripristina').last);
    await tester.pumpAndSettle();
    expect(fake.calls, ['restore:file']);
    expect(changed(), isTrue);
    expect(find.text('Salva un backup ora'), findsOneWidget);

    // A second restore over notes is refused (the first message must go before a new one shows).
    tester
        .state<ScaffoldMessengerState>(find.byType(ScaffoldMessenger))
        .clearSnackBars();
    await tester.pump();
    await tester.tap(find.text('Ripristina da un file'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), _code);
    await tester.tap(find.text('Ripristina').last);
    await tester.pumpAndSettle();
    expect(find.textContaining('installazione nuova'), findsOneWidget);
  });
}

/// A core for the home page: one note, and the backup state of [FakeBackupCore].
class HomeCore {
  HomeCore(this.backup);
  final FakeBackupCore backup;

  String call(String request) {
    final op = (jsonDecode(request) as Map<String, dynamic>)['op'];
    final ok = switch (op) {
      'notes' => [
        {
          'id': 'n1',
          'text': 'Chiamare il dentista',
          'status': 'open',
          'due': null,
          'due_confirmed': false,
          'notification_id': 1,
        },
      ],
      'reminders' || 'list' || 'suggestions' => <Object?>[],
      'next_suggestion' => {'on': null},
      'family' => null,
      _ => null,
    };
    return op.toString().startsWith('backup') || op == 'restore'
        ? backup.call(request)
        : jsonEncode({'ok': ok});
  }
}

Future<void> _pumpHome(WidgetTester tester, FakeBackupCore backup) async {
  final dir = Directory.systemTemp.createTempSync('regia-home-test');
  addTearDown(() => dir.deleteSync(recursive: true));
  await tester.pumpWidget(
    RegiaApp(
      regia: Regia(
        HomeCore(backup).call,
        clock: () => DateTime(2026, 12, 22, 10),
      ),
      sync: (_, [_]) async {},
      backupFiles: BackupFiles(
        save: (_, _) async => true,
        pick: () async => null,
        tempDir: () async => dir.path,
      ),
    ),
  );
  await tester.pumpAndSettle();
}

void _homeTests() {
  testWidgets(
    'the app bar nudges until a backup was saved, and opens the page',
    (tester) async {
      await _pumpHome(tester, FakeBackupCore());
      expect(find.byTooltip('Backup: da fare'), findsOneWidget);
      await tester.tap(find.byTooltip('Backup: da fare'));
      await tester.pumpAndSettle();
      expect(find.text('Crea il codice di recupero'), findsOneWidget);
    },
  );

  testWidgets('a recent backup removes the nudge', (tester) async {
    await _pumpHome(
      tester,
      FakeBackupCore()
        ..setUp = true
        ..confirmed = true
        ..last = '2026-12-20T10:00:00+01:00',
    );
    expect(find.byTooltip('Backup'), findsOneWidget);
    expect(find.byTooltip('Backup: da fare'), findsNothing);
  });
}

String _today() {
  final n = DateTime.now();
  return '${n.year}-${n.month.toString().padLeft(2, '0')}-${n.day.toString().padLeft(2, '0')}';
}
