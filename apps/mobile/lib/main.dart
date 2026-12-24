// Regìa: write or dictate a note, confirm the reminder the rules propose, get notified. MVP-2 adds a shopping list
// that proposes (never adds) what you usually buy again. MVP-3 shares that list and assigned reminders in a family.
// MVP-4 keeps the family in sync with the app closed and says when you are near a saved shop. MVP-5b adds an
// encrypted backup; MVP-9 takes text shared from other apps (share.dart). The entry point is here; the screens are in app.dart (shell), home.dart (the three tabs),
// backup.dart, family.dart, places.dart and onboarding.dart.
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:path_provider/path_provider.dart';

import 'app.dart';
import 'backup.dart';
import 'background.dart';
import 'format.dart';
import 'places.dart';
import 'regia.dart';
import 'reminders.dart';
import 'share.dart';

// Tests and the other screens reach these through `main.dart`.
export 'app.dart';
export 'format.dart';
export 'home.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final regia = Regia.native();
  final dir = await getApplicationSupportDirectory();
  String? startError;
  try {
    regia.open('${dir.path}/regia');
  } on RegiaError catch (e) {
    startError = describe(e);
  }
  // A marker next to the core's directory, not inside it: the core owns what is in there.
  final seen = File('${dir.path}/onboarded');
  final first = !seen.existsSync();
  final reminders = Reminders();
  try {
    // The first time the welcome page explains the permission before Android asks for it.
    await reminders.init(ask: !first, onAction: onReminderAction);
  } on Object {
    // Notifications unavailable: notes still work, and every sync reports what it could not schedule.
  }
  runApp(
    RegiaApp(
      regia: regia,
      sync: reminders.sync,
      askExact: reminders.askExact,
      places: nativePlaces(),
      backupFiles: nativeBackupFiles(),
      share: Platform.isAndroid ? nativeShare() : null,
      planSync: (inFamily) => planBackgroundSync(inFamily: inFamily),
      startError: startError,
      exactAllowed: reminders.exactAllowed,
      allowExact: () => reminders.askExact(again: true),
      showOnboarding: first,
      onOnboarded: () {
        seen.writeAsStringSync('1');
        reminders.askNotifications().ignore();
      },
    ),
  );
}
