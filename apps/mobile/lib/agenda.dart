// The agenda: appointments and dated reminders by day, for a day or a week, for everyone or for one person. The
// functions on top are pure, so that the home page and the notifications count time in the same way.
import 'package:flutter/material.dart';

import 'format.dart';
import 'regia.dart';

/// How long an appointment without an end is taken to last, to tell what is over and what overlaps.
const _usual = Duration(hours: 1);

/// Who takes part in [n]: null is everyone, an empty text is this phone's person.
String? whose(Note n) => n.mine && n.assignedTo == null
    ? (n.appointment?.family ?? false ? null : '')
    : n.mine
    ? ''
    : n.assignedTo;

Duration lengthOf(Note n) => n.appointment?.ends?.difference(n.due!) ?? _usual;

/// The time [n] is next about: its date, or for an appointment that repeats the first turn that is not over.
DateTime? currentOf(Note n, DateTime now) {
  final due = n.due?.toLocal();
  if (due == null || n.appointment == null || n.repeat == null) return due;
  final open = now.subtract(lengthOf(n));
  return due.isAfter(open) ? due : n.repeat!.after(open);
}

/// An appointment that will not happen again and has ended: nothing is left to do about it.
bool isOver(Note n, DateTime now) =>
    n.appointment != null &&
    n.repeat == null &&
    n.due != null &&
    !n.due!.add(lengthOf(n)).isAfter(now);

/// The times of [n] from [from] and before [to]. A reminder that repeats is listed once: it moves on when done.
List<DateTime> turns(Note n, DateTime from, DateTime to) {
  final due = n.due?.toLocal();
  if (due == null) return const [];
  final all = <DateTime>[];
  var at = due;
  if (n.repeat != null && n.appointment != null && at.isBefore(from)) {
    at = n.repeat!.after(from.subtract(const Duration(microseconds: 1)));
  }
  while (at.isBefore(to)) {
    if (!at.isBefore(from)) all.add(at);
    if (n.repeat == null || n.appointment == null) break;
    at = n.repeat!.after(at);
  }
  return all;
}

/// The appointments among [notes] that share people and time with one of [who] from [start] to [end].
List<(DateTime, Note)> overlaps(
  Iterable<Note> notes,
  DateTime start,
  DateTime? end,
  String? who, {
  String? except,
}) {
  final until = end ?? start.add(_usual);
  return [
    for (final n in notes)
      if (n.appointment != null &&
          n.id != except &&
          (who == null || whose(n) == null || whose(n) == who))
        for (final at in turns(n, start.subtract(lengthOf(n)), until))
          if (at.add(lengthOf(n)).isAfter(start)) (at, n),
  ];
}

/// "16:00", or "16:00–19:00" when the end is known; with the day when it ends on another one.
String span(DateTime start, DateTime? end) {
  if (end == null) return hour(start);
  final sameDay = DateUtils.isSameDay(start.toLocal(), end.toLocal());
  return '${hour(start)}–${sameDay ? hour(end) : when(end)}';
}

class AgendaTab extends StatefulWidget {
  const AgendaTab({
    super.key,
    required this.notes,
    required this.members,
    required this.now,
    required this.onTap,
  });

  final List<Note> notes;

  /// The other members of the family, for the filter.
  final List<Member> members;
  final DateTime now;
  final void Function(Note) onTap;

  @override
  State<AgendaTab> createState() => _AgendaTabState();
}

class _AgendaTabState extends State<AgendaTab> {
  late DateTime _from = DateUtils.dateOnly(widget.now);
  bool _week = true;

  /// Null shows everyone; an empty text, this phone's person.
  String? _who;

  void _move(int by) => setState(
    () => _from = DateUtils.addDaysToDate(_from, by * (_week ? 7 : 1)),
  );

  @override
  Widget build(BuildContext context) {
    final days = [
      for (var i = 0; i < (_week ? 7 : 1); i++)
        DateUtils.addDaysToDate(_from, i),
    ];
    // What is everyone's concerns each person too.
    final shown = widget.notes.where(
      (n) => _who == null || whose(n) == null || whose(n) == _who,
    );
    return Column(
      children: [
        Row(
          children: [
            IconButton(
              tooltip: _week ? 'Settimana precedente' : 'Giorno precedente',
              icon: const Icon(Icons.chevron_left),
              onPressed: () => _move(-1),
            ),
            Expanded(
              child: TextButton(
                onPressed: () =>
                    setState(() => _from = DateUtils.dateOnly(widget.now)),
                child: Text(
                  _week ? '${day(days.first)} – ${day(days.last)}' : day(_from),
                ),
              ),
            ),
            IconButton(
              tooltip: _week ? 'Settimana successiva' : 'Giorno successivo',
              icon: const Icon(Icons.chevron_right),
              onPressed: () => _move(1),
            ),
            TextButton(
              onPressed: () => setState(() => _week = !_week),
              child: Text(_week ? 'Giorno' : 'Settimana'),
            ),
          ],
        ),
        if (widget.members.isNotEmpty)
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: 12),
            child: Wrap(
              spacing: 8,
              children: [
                for (final (label, who) in [
                  ('Tutti', null),
                  ('Io', ''),
                  for (final m in widget.members) (m.name, m.name),
                ])
                  ChoiceChip(
                    label: Text(label),
                    selected: _who == who,
                    onSelected: (_) => setState(() => _who = who),
                  ),
              ],
            ),
          ),
        Expanded(
          child: ListView(
            children: [
              for (final d in days) ..._day(context, d, shown),
              const SizedBox(height: 16),
            ],
          ),
        ),
      ],
    );
  }

  List<Widget> _day(BuildContext context, DateTime d, Iterable<Note> shown) {
    final all = [
      for (final n in shown)
        for (final at in turns(n, d, DateUtils.addDaysToDate(d, 1))) (at, n),
    ]..sort((a, b) => a.$1.compareTo(b.$1));
    final theme = Theme.of(context);
    return [
      Padding(
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
        child: Semantics(
          header: true,
          child: Text(
            DateUtils.isSameDay(d, widget.now) ? 'Oggi, ${day(d)}' : day(d),
            style: theme.textTheme.titleSmall?.copyWith(
              color: theme.colorScheme.primary,
            ),
          ),
        ),
      ),
      if (all.isEmpty)
        const ListTile(dense: true, title: Text('Niente in programma')),
      for (final (at, n) in all)
        ListTile(
          leading: Icon(
            n.appointment == null ? Icons.check_circle_outline : Icons.event,
            semanticLabel: n.appointment == null ? 'Promemoria' : 'Impegno',
          ),
          title: Text(n.text),
          subtitle: Text(
            [
              span(
                at,
                n.appointment?.ends == null ? null : at.add(lengthOf(n)),
              ),
              if (n.repeat != null) n.repeat!.label,
              ?people(n),
            ].join(' · '),
          ),
          onTap: () => widget.onTap(n),
        ),
    ];
  }
}

/// Whose a shared note is, in words; null for one that is only this person's.
String? people(Note n) => switch (whose(n)) {
  null => 'tutta la famiglia',
  '' => n.assignedTo == null ? null : 'per te',
  final name => 'per $name',
};
