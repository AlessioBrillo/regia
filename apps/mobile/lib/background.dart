// What runs with the app closed: the planning of the reminders and a family sync (WorkManager), a notice when the person enters a saved
// shop (system geofence) and the buttons of a reminder. All open the same store as the app; the core serialises their
// syncs with a file lock.
// Places are coordinates in the geofence registry of this phone only: never synced, logged or sent anywhere.
import 'dart:async';

import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:native_geofence/native_geofence.dart';
import 'package:path_provider/path_provider.dart';
import 'package:workmanager/workmanager.dart';

import 'regia.dart';
import 'reminders.dart';

const _syncTask = 'family-sync';
const _planTask = 'plan-reminders';
const _placePrefix = 'place:';

/// At most this many places, so the registry stays small and the explanation stays short.
const maxPlaces = 5;

/// Fixed radius around a saved shop. ponytail: one value; make it a choice if the trial (HT-14) asks for it.
const placeRadiusMeters = 150.0;

String placeId(String name) => '$_placePrefix$name';

/// The place name inside a geofence id, or null for an id that is not ours.
String? placeName(String id) =>
    id.startsWith(_placePrefix) ? id.substring(_placePrefix.length) : null;

/// Syncs the family, if there is one, and reschedules every reminder from the core. Returns what is new for this
/// person, or null. Offline is silent: the next run tries again and nothing queued is lost.
Future<String?> backgroundSync(
  Regia regia,
  Future<void> Function(List<Note>, [Nudge?]) schedule,
) async {
  String? news;
  if (regia.family() != null) {
    try {
      news = (await regia.syncFamily()).news;
    } on RegiaError {
      // Relay unreachable or membership not settled: shown by the app when it is opened.
    }
  }
  await planReminders(regia, schedule);
  return news;
}

/// Schedules every reminder again from the core, and empties the bin of what has been there for 30 days.
Future<void> planReminders(
  Regia regia,
  Future<void> Function(List<Note>, [Nudge?]) schedule,
) {
  try {
    regia.emptyBin();
  } on RegiaError {
    // Tried again within the hour; the reminders matter more.
  }
  return schedule(regia.reminders(), nudgeFor(regia.nextSuggestion()));
}

/// "Sei vicino a «Coop»: in lista latte, pane e uova." Null for an empty list: nothing to say.
String? nearbyText(String place, List<Note> items) {
  if (items.isEmpty) return null;
  final names = [for (final n in items.take(3)) n.text];
  final rest = items.length - names.length;
  final what = rest > 0
      ? '${names.join(', ')} e altre $rest'
      : names.length == 1
      ? names.first
      : '${names.sublist(0, names.length - 1).join(', ')} e ${names.last}';
  return 'Sei vicino a «$place»: in lista $what.';
}

/// Does what a reminder's button says, then tells the family. Returns what to show the person, or null: a note
/// already closed is no news, anything else that was not saved is. The local change and its alarm come first,
/// because the network may take longer than the system allows.
Future<String?> reminderAction(
  Regia regia,
  String? action,
  String id,
  Future<void> Function(List<Note>, [Nudge?]) schedule,
) async {
  try {
    switch (action) {
      case doneAction:
        regia.complete(id);
      case laterAction:
        regia.confirm(id, regia.now.add(const Duration(hours: 1)));
      default:
        return null;
    }
  } on RegiaError catch (e) {
    if (e.kind != 'not_found') return 'Non ho salvato la scelta: apri Regìa.';
  }
  await planReminders(regia, schedule);
  return regia.family() == null ? null : backgroundSync(regia, schedule);
}

/// The entry point of the reminder buttons.
@pragma('vm:entry-point')
Future<void> onReminderAction(NotificationResponse response) async {
  final id = response.payload;
  if (id == null) return;
  try {
    await _withStore((regia, reminders) async {
      final say = await reminderAction(
        regia,
        response.actionId,
        id,
        reminders.sync,
      );
      if (say != null) await reminders.show(Reminders.newsId, say);
    });
  } on Object {
    // Store not openable: the note is still open, and the app reports it when opened.
  }
}

/// Opens the store the way `main` does and runs [body] with it and a notifier that cannot ask for permissions.
Future<void> _withStore(Future<void> Function(Regia, Reminders) body) async {
  final regia = Regia.native();
  final dir = await getApplicationSupportDirectory();
  regia.open('${dir.path}/regia');
  final reminders = Reminders();
  await reminders.init(ask: false);
  await body(regia, reminders);
}

/// The WorkManager entry point. A failure here never becomes a retry storm: the next period runs again.
@pragma('vm:entry-point')
void callbackDispatcher() {
  Workmanager().executeTask((task, input) async {
    try {
      await _withStore((regia, reminders) async {
        if (task == _planTask) return planReminders(regia, reminders.sync);
        final news = await backgroundSync(regia, reminders.sync);
        if (news != null) await reminders.show(Reminders.newsId, news);
      });
    } on Object {
      // Store not openable or notifications unavailable: the app reports it when opened.
    }
    return true;
  });
}

/// The geofence entry point. The system gives a callback only a few seconds, so it first says what the last sync
/// left in the list, then syncs and says it again if something changed.
@pragma('vm:entry-point')
Future<void> onPlaceEntered(GeofenceCallbackParams params) async {
  if (params.event != GeofenceEvent.enter) return;
  try {
    await _withStore((regia, reminders) async {
      Future<void> say() async {
        for (final g in params.geofences) {
          final name = placeName(g.id);
          final text = name == null ? null : nearbyText(name, regia.list());
          if (text != null) await reminders.show(Reminders.nearbyId, text);
        }
      }

      await say();
      final news = await backgroundSync(regia, reminders.sync);
      if (news == null) return;
      await say();
      // The sync brings news once: a reminder given or closed must not be lost here.
      await reminders.show(Reminders.newsId, news);
    });
  } on Object {
    // Nothing useful to do without the store.
  }
}

/// Starts the hourly planning of the reminders, always, and the periodic sync only in a family. Safe to call at every
/// start. When the exact-alarm permission is taken away Android drops the exact alarms, and at the next reboot the
/// notification plugin drops what is left: without this, reminders stay silent until the app is opened.
Future<void> planBackgroundSync({required bool inFamily}) async {
  final manager = Workmanager();
  await manager.initialize(callbackDispatcher);
  await manager.registerPeriodicTask(
    _planTask,
    _planTask,
    frequency: const Duration(hours: 1),
    existingWorkPolicy: ExistingPeriodicWorkPolicy.update,
  );
  if (!inFamily) return manager.cancelByUniqueName(_syncTask);
  await manager.registerPeriodicTask(
    _syncTask,
    _syncTask,
    // The Android minimum; the system may run it later to save battery.
    frequency: const Duration(minutes: 15),
    constraints: Constraints(networkType: NetworkType.connected),
    existingWorkPolicy: ExistingPeriodicWorkPolicy.update,
  );
}
