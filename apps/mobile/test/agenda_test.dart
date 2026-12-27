// How the agenda and the notifications count time: turns, ends, overlaps and notices. No plugin, no core.
import 'package:flutter_test/flutter_test.dart';
import 'package:regia/agenda.dart';
import 'package:regia/format.dart';
import 'package:regia/regia.dart';
import 'package:regia/reminders.dart';

Note visit(
  DateTime start, {
  int hours = 1,
  Repeat? repeat,
  List<int> notices = const [60],
  bool family = false,
  bool mine = true,
  String? name,
}) => Note(
  id: 'v$start$name',
  text: 'Visita',
  due: start,
  dueConfirmed: true,
  notificationId: 5,
  repeat: repeat,
  notices: notices,
  mine: mine,
  assignedTo: name,
  appointment: Appointment(
    ends: start.add(Duration(hours: hours)),
    family: family,
  ),
);

void main() {
  final ten = DateTime(2025, 12, 16, 10);

  test('an appointment is announced before it starts, and only once', () {
    final n = visit(ten);
    final nine = DateTime(2025, 12, 16, 9);
    final before = plan([n], [], DateTime(2025, 12, 16, 8));
    expect(before.schedule.single.$2, nine);
    expect(bodyFor(n, nine, before.schedule.single.$4), 'Visita\nAlle 10:00');
    // Half past nine: it was announced, or is on its way. Nothing rings again at ten.
    final id = occasionId(n, nine);
    final after = plan([n], [id], DateTime(2025, 12, 16, 9, 30));
    expect(after.schedule, isEmpty);
    expect(after.cancel, isEmpty);
  });

  test('what is before nine is announced the evening before too', () {
    final early = DateTime(2025, 12, 16, 8);
    final notices = usualNotices(early, DateTime(2025, 12, 14));
    expect(notices, [720, 60]);
    expect(noticeLabel(720, early), 'la sera prima alle 20:00');
    expect(
      [
        for (final (at, _) in occasions(
          visit(early, notices: notices),
          DateTime(2025, 12, 14),
        ))
          at,
      ],
      [DateTime(2025, 12, 15, 20), DateTime(2025, 12, 16, 7)],
    );
    // Written at 7:30: too late for both, so it is announced when it starts.
    expect(usualNotices(early, DateTime(2025, 12, 16, 7, 30)), isEmpty);
    expect(usualNotices(ten, DateTime(2025, 12, 14)), [60]);
  });

  test('a notice of the next turn that is on its way is kept', () {
    final weekly = Repeat(1, 'week', DateTime(2025, 12, 2, 10));
    final n = visit(DateTime(2025, 12, 2, 10), repeat: weekly);
    final now = DateTime(2025, 12, 16, 9, 1);
    final id = occasionId(n, DateTime(2025, 12, 16, 9));
    final p = plan([n], [id], now);
    expect(p.cancel, isEmpty);
    expect(p.schedule.first.$2, DateTime(2025, 12, 23, 9));
  });

  test('the agenda shows every turn and the home page the one to come', () {
    final weekly = Repeat(1, 'week', DateTime(2025, 12, 2, 10));
    final n = visit(DateTime(2025, 12, 2, 10), repeat: weekly);
    expect(turns(n, DateTime(2025, 12, 15), DateTime(2025, 12, 31)), [
      DateTime(2025, 12, 16, 10),
      DateTime(2025, 12, 23, 10),
      DateTime(2025, 12, 30, 10),
    ]);
    final during = DateTime(2025, 12, 16, 10, 30);
    expect(currentOf(n, during), ten);
    expect(
      currentOf(n, DateTime(2025, 12, 16, 11)),
      DateTime(2025, 12, 23, 10),
    );
    expect(isOver(visit(ten), during), false);
    expect(isOver(visit(ten), DateTime(2025, 12, 16, 11)), true);
    expect(agenda([visit(ten)], DateTime(2025, 12, 16, 12)), isEmpty);
    expect(agenda([visit(ten, mine: false, name: 'Anna')], during).keys, [
      'Oggi',
    ]);
  });

  test('two appointments overlap when they share people and time', () {
    final all = [
      visit(ten, hours: 2),
      visit(ten, name: 'Anna', mine: false, family: true),
      visit(DateTime(2025, 12, 16, 15), family: true),
    ];
    int count(DateTime start, String? who) =>
        overlaps(all, start, null, who).length;
    expect(count(DateTime(2025, 12, 16, 11), ''), 1);
    expect(
      count(DateTime(2025, 12, 16, 12), ''),
      0,
      reason: 'one ends as the other starts',
    );
    expect(count(ten, 'Anna'), 1);
    expect(count(ten, null), 2, reason: 'everyone is both');
    expect(count(DateTime(2025, 12, 16, 15, 30), 'Anna'), 1);
  });
}
