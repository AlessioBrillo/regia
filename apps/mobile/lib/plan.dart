// The sheet where a person confirms or changes an appointment: when, until when, whose, and when to be reminded.
import 'package:flutter/material.dart';

import 'agenda.dart';
import 'format.dart';
import 'regia.dart';

/// Everyone in the family, as the core names it.
const everyone = 'family';

/// An appointment being decided. Nothing is stored until the person confirms it.
class Draft {
  Draft({this.starts, this.ends, this.who, List<int>? notices, DateTime? now})
    : notices =
          notices ?? (starts == null ? const [60] : usualNotices(starts, now!));

  DateTime? starts;
  DateTime? ends;

  /// Null for this person alone, [everyone], or a person id.
  String? who;
  List<int> notices;

  /// Moves the start; the length stays, and so do the notices that can still come.
  void move(DateTime to, DateTime now) {
    final was = starts;
    if (was != null && ends != null) ends = to.add(ends!.difference(was));
    notices = usualNotices(to, now);
    starts = to;
  }
}

/// What a person chose on the sheet. [confirmed] keeps the draft as it is now.
enum PlanChoice { confirmed, reminder, note, discard }

/// Shows [draft] for [text] and lets the person change it. Null when dismissed: nothing is decided.
/// [fresh]: the note was just written, so it can also be a reminder, a plain note or nothing.
Future<PlanChoice?> showPlan(
  BuildContext context, {
  required String text,
  required Draft draft,
  required DateTime now,
  required List<Member> members,
  required List<Note> notes,
  required Future<DateTime?> Function(DateTime?) pick,
  String? read,
  String? except,
  bool fresh = true,
}) => showModalBottomSheet<PlanChoice>(
  context: context,
  isScrollControlled: true,
  builder: (context) => StatefulBuilder(
    builder: (context, set) {
      final starts = draft.starts;
      final others = members.where((m) => !m.me);
      final me = members.where((m) => m.me).firstOrNull;
      String whoLabel(String? who) => who == null
          ? 'Solo per me'
          : who == everyone
          ? 'Tutta la famiglia'
          : who == me?.person
          ? 'Per me, lo vede la famiglia'
          : 'Per ${members.where((m) => m.person == who).firstOrNull?.name ?? '?'}, lo vede la famiglia';
      final person = draft.who == everyone
          ? null
          : draft.who == null || draft.who == me?.person
          ? ''
          : members.where((m) => m.person == draft.who).firstOrNull?.name;
      final clash = starts == null
          ? const <(DateTime, Note)>[]
          : overlaps(notes, starts, draft.ends, person, except: except);
      return SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(16),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(text, style: Theme.of(context).textTheme.bodyLarge),
              const SizedBox(height: 8),
              Text(
                fresh ? 'È un impegno?' : 'Modifica impegno',
                style: Theme.of(context).textTheme.titleMedium,
              ),
              if (read != null) Text(read),
              ListTile(
                contentPadding: EdgeInsets.zero,
                leading: const Icon(Icons.event),
                title: Text(
                  starts == null
                      ? 'Scegli quando'
                      : '${day(starts)}, ${span(starts, draft.ends)}',
                ),
                onTap: () async {
                  final at = await pick(starts);
                  if (at != null) set(() => draft.move(at, now));
                },
              ),
              if (starts != null)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: const Icon(Icons.timelapse),
                  title: Text(
                    draft.ends == null
                        ? 'Fine: non indicata'
                        : 'Fine: ${hour(draft.ends!)}',
                  ),
                  onTap: () async {
                    final end = await showTimePicker(
                      context: context,
                      helpText: 'A che ora finisce?',
                      initialTime: TimeOfDay.fromDateTime(
                        draft.ends ?? starts.add(const Duration(hours: 1)),
                      ),
                    );
                    if (end == null) return;
                    var at = DateTime(
                      starts.year,
                      starts.month,
                      starts.day,
                      end.hour,
                      end.minute,
                    );
                    // "Fino all'una" di una cena: the next day.
                    if (!at.isAfter(starts)) {
                      at = DateTime(
                        at.year,
                        at.month,
                        at.day + 1,
                        at.hour,
                        at.minute,
                      );
                    }
                    set(() => draft.ends = at);
                  },
                ),
              if (others.isNotEmpty)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: Icon(
                    draft.who == null ? Icons.lock_outline : Icons.group,
                  ),
                  title: Text(whoLabel(draft.who)),
                  onTap: () async {
                    final who = await _choose(context, 'Di chi è?', [
                      for (final w in [
                        null,
                        everyone,
                        ?me?.person,
                        for (final m in others) m.person,
                      ])
                        (whoLabel(w), w),
                    ]);
                    if (who != null) set(() => draft.who = who.$1);
                  },
                ),
              if (starts != null)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: const Icon(Icons.notifications_none),
                  title: Text(noticesLabel(draft.notices, starts)),
                  onTap: () async {
                    final n = await chooseNotices(
                      context,
                      draft.notices,
                      starts,
                    );
                    if (n != null) set(() => draft.notices = n);
                  },
                ),
              for (final (at, n) in clash)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: Icon(
                    Icons.warning_amber,
                    color: Theme.of(context).colorScheme.error,
                  ),
                  title: Text('Si sovrappone a «${n.text}», ${when(at)}'),
                ),
              const SizedBox(height: 8),
              Wrap(
                alignment: WrapAlignment.end,
                spacing: 8,
                children: [
                  if (fresh) ...[
                    TextButton(
                      onPressed: () =>
                          Navigator.pop(context, PlanChoice.discard),
                      child: const Text('Elimina nota'),
                    ),
                    TextButton(
                      onPressed: () => Navigator.pop(context, PlanChoice.note),
                      child: const Text('Solo nota'),
                    ),
                    OutlinedButton(
                      onPressed: () =>
                          Navigator.pop(context, PlanChoice.reminder),
                      child: const Text('È un promemoria'),
                    ),
                  ],
                  FilledButton(
                    onPressed: starts == null
                        ? null
                        : () => Navigator.pop(context, PlanChoice.confirmed),
                    child: const Text('Conferma'),
                  ),
                ],
              ),
            ],
          ),
        ),
      );
    },
  ),
);

/// "Avviso: 1 ora prima e la sera prima alle 20:00".
String noticesLabel(List<int> notices, DateTime start) =>
    'Avviso: ${(notices.isEmpty ? [0] : notices).map((m) => noticeLabel(m, start)).join(' e ')}';

/// Lets the person tick when to be reminded of something at [start]. Null when dismissed.
Future<List<int>?> chooseNotices(
  BuildContext context,
  List<int> chosen,
  DateTime start,
) {
  final s = start.toLocal();
  final evening = s
      .difference(DateTime(s.year, s.month, s.day - 1, 20))
      .inMinutes;
  final on = {
    ...chosen.isEmpty ? [0] : chosen,
  };
  final options = {0, 15, 30, 60, 120, evening, 1440, ...on}.toList()..sort();
  return showModalBottomSheet<List<int>>(
    context: context,
    isScrollControlled: true,
    builder: (context) => StatefulBuilder(
      builder: (context, set) => SafeArea(
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              const ListTile(title: Text('Quando ti avviso?')),
              for (final m in options)
                CheckboxListTile(
                  title: Text(noticeLabel(m, s)),
                  value: on.contains(m),
                  onChanged: (v) =>
                      set(() => v ?? false ? on.add(m) : on.remove(m)),
                ),
              Padding(
                padding: const EdgeInsets.all(16),
                child: FilledButton(
                  // At the exact time alone is what an empty list means.
                  onPressed: on.isEmpty
                      ? null
                      : () => Navigator.pop(
                          context,
                          on.length == 1 && on.contains(0)
                              ? <int>[]
                              : on.toList(),
                        ),
                  child: const Text('Va bene'),
                ),
              ),
            ],
          ),
        ),
      ),
    ),
  );
}

/// One of [options]; the record tells a choice of null from a dismissal.
Future<(String?,)?> _choose(
  BuildContext context,
  String title,
  List<(String, String?)> options,
) => showModalBottomSheet<(String?,)>(
  context: context,
  isScrollControlled: true,
  builder: (context) => SafeArea(
    child: SingleChildScrollView(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          ListTile(title: Text(title)),
          for (final (label, value) in options)
            ListTile(
              title: Text(label),
              onTap: () => Navigator.pop(context, (value,)),
            ),
        ],
      ),
    ),
  ),
);
