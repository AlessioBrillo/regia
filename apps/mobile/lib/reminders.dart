// Local notifications for confirmed reminders. The core's reminder list is the truth: every change and every start
// reschedules from it, so a reboot, an update or a missed cancel cannot leave a stale or missing alarm.
import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:timezone/timezone.dart' as tz;

import 'regia.dart';

class Reminders {
  final _plugin = FlutterLocalNotificationsPlugin();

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
    ),
    iOS: DarwinNotificationDetails(),
  );

  Future<void> init() async {
    await _plugin.initialize(
      settings: const InitializationSettings(
        android: AndroidInitializationSettings('@mipmap/ic_launcher'),
        iOS: DarwinInitializationSettings(),
      ),
    );
    final android = _plugin
        .resolvePlatformSpecificImplementation<
          AndroidFlutterLocalNotificationsPlugin
        >();
    await android?.requestNotificationsPermission();
    if (await android?.canScheduleExactNotifications() == false) {
      await android?.requestExactAlarmsPermission();
    }
  }

  /// Replaces every scheduled notification with [due] (the core's `reminders`).
  Future<void> sync(List<Note> due) async {
    final android = _plugin
        .resolvePlatformSpecificImplementation<
          AndroidFlutterLocalNotificationsPlugin
        >();
    // Without the exact-alarm permission Android may delay a reminder by minutes, but still delivers it.
    final exact = await android?.canScheduleExactNotifications() ?? true;
    await _plugin.cancelAll();
    for (final n in due) {
      await _plugin.zonedSchedule(
        id: n.notificationId,
        scheduledDate: tz.TZDateTime.from(n.due!, tz.UTC),
        notificationDetails: _details,
        androidScheduleMode: exact
            ? AndroidScheduleMode.exactAllowWhileIdle
            : AndroidScheduleMode.inexactAllowWhileIdle,
        title: 'Regìa',
        body: n.text,
      );
    }
  }
}
