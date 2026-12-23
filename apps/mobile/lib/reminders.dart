// Local notifications for confirmed reminders. The core's reminder list is the truth: every change and every start
// reschedules from it, so a reboot, an update or a missed cancel cannot leave a stale or missing alarm.
import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:timezone/timezone.dart' as tz;

import 'regia.dart';

/// One proposal from the shopping habits, shown at [at]. It is worded as a proposal, never as a reminder, and
/// names no item: the person opens the app to decide.
class Nudge {
  Nudge(this.at);
  final DateTime at;
}

/// The nudge for the first proposal: 18:00 that day, or tomorrow 18:00 if that moment has passed.
Nudge? nudgeFor(DateTime? day) {
  if (day == null) return null;
  final now = DateTime.now();
  final at = DateTime(day.year, day.month, day.day, 18);
  return Nudge(
    at.isAfter(now) ? at : DateTime(now.year, now.month, now.day + 1, 18),
  );
}

/// When to ring for [n]: at its date and, if it repeats, at the three times after it, so that a turn nobody ticked
/// does not silence the next ones. shortcut: a phone where Regìa neither opens nor syncs for four turns stops
/// ringing; every start and background sync plans them again.
List<DateTime> occasions(Note n, DateTime now) {
  final times = [if (n.due!.isAfter(now)) n.due!.toLocal()];
  var last = n.due!.isAfter(now) ? n.due!.toLocal() : now;
  for (var i = 0; n.repeat != null && i < 3; i++) {
    times.add(last = n.repeat!.after(last));
  }
  return times;
}

/// The buttons of a reminder. They work with the app closed; the note id travels as the notification's payload.
const doneAction = 'done';
const laterAction = 'later';

class Reminders {
  final _plugin = FlutterLocalNotificationsPlugin();

  /// Notification ids of notes are always positive, so 0 is free for the nudge and the negatives for the notices
  /// shown at once from the background.
  static const nudgeId = 0;
  static const newsId = -1;
  static const nearbyId = -2;

  static const _nudgeDetails = NotificationDetails(
    android: AndroidNotificationDetails(
      'proposals',
      'Proposte',
      channelDescription: 'Cosa potrebbe servirti, da decidere tu',
      importance: Importance.defaultImportance,
      visibility: NotificationVisibility.private,
    ),
    iOS: DarwinNotificationDetails(),
  );

  static const _noticeDetails = NotificationDetails(
    android: AndroidNotificationDetails(
      'family',
      'Famiglia',
      channelDescription:
          'Novità dalla tua famiglia e promemoria vicino ai negozi',
      importance: Importance.defaultImportance,
      // The text is hidden on a locked screen (T-04).
      visibility: NotificationVisibility.private,
    ),
    iOS: DarwinNotificationDetails(),
  );

  static const _details = NotificationDetails(
    android: AndroidNotificationDetails(
      'reminders',
      'Promemoria',
      channelDescription: 'Promemoria confermati da te',
      importance: Importance.high,
      priority: Priority.high,
      category: AndroidNotificationCategory.reminder,
      // The text is hidden on a locked screen (T-04).
      visibility: NotificationVisibility.private,
      actions: [
        AndroidNotificationAction(doneAction, 'Fatto'),
        AndroidNotificationAction(laterAction, "Tra un'ora"),
      ],
    ),
    iOS: DarwinNotificationDetails(),
  );

  Future<void> _last = Future.value();
  bool _askedExact = false;

  AndroidFlutterLocalNotificationsPlugin? get _android => _plugin
      .resolvePlatformSpecificImplementation<
        AndroidFlutterLocalNotificationsPlugin
      >();

  /// Sets up the plugin and, unless [ask] is false (a background task cannot show a dialog), asks for the
  /// notification permission (a system dialog, shown once by Android).
  /// [onAction] handles the buttons, in an isolate of its own: a top-level function.
  Future<void> init({
    bool ask = true,
    DidReceiveBackgroundNotificationResponseCallback? onAction,
  }) async {
    await _plugin.initialize(
      settings: const InitializationSettings(
        android: AndroidInitializationSettings('@mipmap/ic_launcher'),
        iOS: DarwinInitializationSettings(),
      ),
      onDidReceiveBackgroundNotificationResponse: onAction,
    );
    if (ask) await _android?.requestNotificationsPermission();
  }

  /// Shows [body] now, under [id] so that a newer notice replaces the older one of the same kind.
  Future<void> show(int id, String body) => _plugin.show(
    id: id,
    title: 'Regìa',
    body: body,
    notificationDetails: _noticeDetails,
  );

  /// Asks for exact alarms at most once per app start, and only when the person has just confirmed a reminder:
  /// on Android 14 the request opens system settings, and inexact alarms still deliver.
  Future<void> askExact() async {
    if (_askedExact) return;
    _askedExact = true;
    if (await _android?.canScheduleExactNotifications() == false) {
      await _android?.requestExactAlarmsPermission();
    }
  }

  /// Replaces every scheduled notification with [due] (the core's `reminders`). Calls run one after the other,
  /// so the newest list always wins. Throws after scheduling the rest if some notification could not be scheduled.
  Future<void> sync(List<Note> due, [Nudge? nudge]) =>
      _last = _last.catchError((Object _) {}).then((_) => _sync(due, nudge));

  Future<void> _sync(List<Note> due, Nudge? nudge) async {
    // Without the exact-alarm permission Android may delay a reminder by minutes, but still delivers it.
    final exact = await _android?.canScheduleExactNotifications() ?? true;
    // Pending only: a reminder already on screen stays until the person dismisses it.
    await _plugin.cancelAllPendingNotifications();
    var failed = 0;
    for (final n in due) {
      // A date passed in the meantime is left out: the plugin refuses it, and it must not stop the others.
      for (final (i, at) in occasions(n, DateTime.now()).indexed) {
        try {
          await _plugin.zonedSchedule(
            // Later times need ids of their own; notes' ids are random, so a neighbour is free in practice.
            id: (n.notificationId + i) & 0x7fffffff,
            scheduledDate: tz.TZDateTime.from(at, tz.UTC),
            notificationDetails: _details,
            androidScheduleMode: exact
                ? AndroidScheduleMode.exactAllowWhileIdle
                : AndroidScheduleMode.inexactAllowWhileIdle,
            title: 'Regìa',
            body: n.text,
            payload: n.id,
          );
        } on Object {
          failed++;
        }
      }
    }
    if (nudge != null && nudge.at.isAfter(DateTime.now())) {
      try {
        await _plugin.zonedSchedule(
          id: nudgeId,
          scheduledDate: tz.TZDateTime.from(nudge.at, tz.UTC),
          notificationDetails: _nudgeDetails,
          androidScheduleMode: AndroidScheduleMode.inexactAllowWhileIdle,
          title: 'Regìa',
          body:
              'Proposta dalla spesa: apri Regìa per vedere cosa potrebbe servirti.',
        );
      } on Object {
        failed++;
      }
    }
    if (failed > 0) throw StateError('$failed reminders not scheduled');
  }
}
