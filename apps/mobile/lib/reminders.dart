// Local notifications for confirmed reminders. The core's reminder list is the truth: every change and every start
// reschedules from it, so a reboot, an update or a missed cancel cannot leave a stale or missing alarm.
import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:timezone/timezone.dart' as tz;

import 'format.dart';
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

/// When to ring for the turn of [n] at [start].
List<DateTime> rings(Note n, DateTime start) => n.notices.isEmpty
    ? [start]
    : [for (final m in n.notices) start.subtract(Duration(minutes: m))];

/// When to ring for [n], with the time it is about: for its date and, if it repeats, for the three times after it, so
/// that a turn nobody ticked does not silence the next ones. Every start and the hourly background job plan them again.
List<(DateTime, DateTime)> occasions(Note n, DateTime now) {
  final starts = [if (n.due!.isAfter(now)) n.due!.toLocal()];
  var last = n.due!.isAfter(now) ? n.due!.toLocal() : now;
  for (var i = 0; n.repeat != null && i < 3; i++) {
    starts.add(last = n.repeat!.after(last));
  }
  return [
    for (final start in starts)
      for (final at in rings(n, start))
        if (at.isAfter(now)) (at, start),
  ];
}

/// How late the system may still deliver: without the exact-alarm permission, or on a sleeping phone, a reminder that
/// is due can be on its way. It must not be cancelled as if it were stale.
const _onItsWay = Duration(days: 1);

/// One id for each time of each note, so that planning the next times never replaces one that has yet to ring.
int occasionId(Note n, DateTime at) {
  final id =
      (n.notificationId + at.millisecondsSinceEpoch ~/ 60000) & 0x7fffffff;
  return id == Reminders.nudgeId ? 1 : id;
}

/// What to do with the [pending] notifications so that the system has exactly what [due] asks for: which to cancel
/// and which times to schedule. A time just passed is neither: if it is still pending, it is about to ring.
({List<int> cancel, List<(int, DateTime, Note, DateTime)> schedule}) plan(
  List<Note> due,
  Iterable<int> pending,
  DateTime now,
) {
  final keep = <int>{};
  for (final n in due) {
    final from = now.subtract(_onItsWay);
    var at = n.due!.toLocal();
    if (at.isBefore(from) && n.repeat != null) at = n.repeat!.after(from);
    // A turn still to come may have a notice that is due now.
    final lead = n.notices.fold(0, (a, b) => a > b ? a : b);
    final last = now.add(Duration(minutes: lead));
    while (!at.isAfter(last)) {
      for (final ring in rings(n, at)) {
        if (!ring.isAfter(now) && !ring.isBefore(from)) {
          keep.add(occasionId(n, ring));
        }
      }
      if (n.repeat == null) break;
      at = n.repeat!.after(at);
    }
  }
  return (
    cancel: [
      for (final id in pending)
        if (!keep.contains(id)) id,
    ],
    schedule: [
      for (final n in due)
        for (final (at, start) in occasions(n, now))
          (occasionId(n, at), at, n, start),
    ],
  );
}

/// What the notification says at [at] about the turn of [n] at [start]: the words, and when it is if not now.
String bodyFor(Note n, DateTime at, DateTime start) {
  if (n.appointment == null && !start.isAfter(at)) return n.text;
  final sameDay =
      start.year == at.year && start.month == at.month && start.day == at.day;
  return '${n.text}\n${sameDay ? 'Alle ${hour(start)}' : when(start)}';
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

  /// For what is still to come: "Fatto" and "Tra un'ora" would close or move the thing itself.
  static const _aheadDetails = NotificationDetails(
    android: AndroidNotificationDetails(
      'reminders',
      'Promemoria',
      channelDescription: 'Promemoria confermati da te',
      importance: Importance.high,
      priority: Priority.high,
      category: AndroidNotificationCategory.reminder,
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
        android: AndroidInitializationSettings('@drawable/ic_notification'),
        iOS: DarwinInitializationSettings(),
      ),
      onDidReceiveBackgroundNotificationResponse: onAction,
    );
    if (ask) await askNotifications();
  }

  /// Shows [body] now, under [id] so that a newer notice replaces the older one of the same kind.
  Future<void> show(int id, String body) => _plugin.show(
    id: id,
    title: 'Regìa',
    body: body,
    notificationDetails: _noticeDetails,
  );

  /// Whether reminders ring at their minute; without the permission they may be late by up to an hour.
  Future<bool> exactAllowed() async =>
      await _android?.canScheduleExactNotifications() ?? true;

  /// Asks for the notification permission (a system dialog, shown once by Android).
  Future<void> askNotifications() async {
    await _android?.requestNotificationsPermission();
  }

  /// Asks for exact alarms at most once per app start, and only when the person has just confirmed a reminder:
  /// on Android 14 the request opens system settings, and inexact alarms still deliver.
  /// [again]: the person tapped the warning, so the page opens whatever was asked before.
  Future<void> askExact({bool again = false}) async {
    if (_askedExact && !again) return;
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
    // Without the exact-alarm permission Android gives a reminder a window of up to an hour.
    final exact = await exactAllowed();
    final pending = await _plugin.pendingNotificationRequests();
    final todo = plan(due, pending.map((p) => p.id), DateTime.now());
    for (final id in todo.cancel) {
      await _plugin.cancel(id: id);
    }
    var failed = 0;
    for (final (id, at, n, start) in todo.schedule) {
      try {
        await _plugin.zonedSchedule(
          id: id,
          scheduledDate: tz.TZDateTime.from(at, tz.UTC),
          notificationDetails: n.appointment == null && !start.isAfter(at)
              ? _details
              : _aheadDetails,
          androidScheduleMode: exact
              ? AndroidScheduleMode.exactAllowWhileIdle
              : AndroidScheduleMode.inexactAllowWhileIdle,
          title: 'Regìa',
          body: bodyFor(n, at, start),
          payload: n.id,
        );
      } on Object {
        failed++;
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
