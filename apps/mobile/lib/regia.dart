// The Rust core (crate `regia-mobile`) through one C function: JSON in, JSON out.
import 'dart:convert';
import 'dart:ffi';
import 'dart:io' show Platform;
import 'dart:isolate';

import 'package:ffi/ffi.dart';

import 'format.dart';

/// A refusal from the core. [kind] is stable and mapped to Italian in the UI; [message] is English detail.
class RegiaError implements Exception {
  RegiaError(this.kind, this.message);
  final String kind;
  final String message;

  @override
  String toString() => 'RegiaError($kind): $message';
}

/// How a note comes back once done. Counted from the first time, so moving one occurrence, or a short month, never
/// shifts the later ones. Computed here and not in the core because only the phone knows its time zone.
class Repeat {
  Repeat(this.every, this.unit, this.from);

  factory Repeat.fromJson(Map<String, dynamic> j) => Repeat(
    j['every'] as int,
    j['unit'] as String,
    // The wall clock of the series, whatever the offset was that day.
    DateTime.parse((j['from'] as String).substring(0, 19)),
  );

  final int every;

  /// `day`, `week`, `month` or `year`.
  final String unit;
  final DateTime from;

  DateTime _nth(int k) {
    final n = k * every;
    final f = from;
    if (unit == 'day' || unit == 'week') {
      final days = unit == 'day' ? n : 7 * n;
      return DateTime(f.year, f.month, f.day + days, f.hour, f.minute);
    }
    final month = f.month + (unit == 'month' ? n : 12 * n);
    final last = DateTime(f.year, month + 1, 0).day;
    final day = f.day < last ? f.day : last;
    return DateTime(f.year, month, day, f.hour, f.minute);
  }

  /// The first occurrence after [t].
  DateTime after(DateTime t) {
    var k = 0;
    while (!_nth(k).isAfter(t)) {
      k++;
    }
    return _nth(k);
  }

  /// "ogni lunedì", "ogni 2 giorni".
  String get label {
    const days = [
      'lunedì',
      'martedì',
      'mercoledì',
      'giovedì',
      'venerdì',
      'sabato',
      'domenica',
    ];
    final (one, many) = switch (unit) {
      'day' => ('giorno', 'giorni'),
      'week' => (days[from.weekday - 1], 'settimane'),
      'month' => ('mese', 'mesi'),
      _ => ('anno', 'anni'),
    };
    return every == 1 ? 'ogni $one' : 'ogni $every $many';
  }
}

/// What an appointment says beyond its start.
class Appointment {
  Appointment({this.ends, required this.family});

  factory Appointment.fromJson(Map<String, dynamic> j) => Appointment(
    ends: j['ends'] == null ? null : DateTime.parse(j['ends'] as String),
    family: j['family'] as bool,
  );

  final DateTime? ends;

  /// The whole family sees it.
  final bool family;
}

class Note {
  Note({
    required this.id,
    required this.text,
    required this.due,
    required this.dueConfirmed,
    required this.notificationId,
    this.assignedTo,
    this.mine = true,
    this.doneAt,
    this.repeat,
    this.appointment,
    this.notices = const [],
    this.done = false,
  });

  factory Note.fromJson(Map<String, dynamic> j) => Note(
    id: j['id'] as String,
    text: j['text'] as String,
    due: j['due'] == null ? null : DateTime.parse(j['due'] as String),
    dueConfirmed: j['due_confirmed'] as bool,
    notificationId: j['notification_id'] as int,
    assignedTo: j['assigned_to'] as String?,
    mine: j['mine'] as bool? ?? true,
    doneAt: j['done_at'] == null
        ? null
        : DateTime.parse(j['done_at'] as String),
    repeat: j['repeat'] == null
        ? null
        : Repeat.fromJson(j['repeat'] as Map<String, dynamic>),
    appointment: j['appointment'] == null
        ? null
        : Appointment.fromJson(j['appointment'] as Map<String, dynamic>),
    notices: (j['notices'] as List?)?.cast<int>() ?? const [],
    done: j['status'] == 'done',
  );

  final String id;
  final String text;

  /// An absolute instant; show it with `toLocal()`.
  final DateTime? due;
  final bool dueConfirmed;
  final int notificationId;

  /// The family member who has to do it, when it is assigned.
  final String? assignedTo;
  final bool mine;

  /// When it was done; only in [Regia.done].
  final DateTime? doneAt;
  final Repeat? repeat;

  /// Present when it happens at [due], instead of being due by then.
  final Appointment? appointment;

  /// When to remind, in minutes before [due]; none means at [due].
  final List<int> notices;
  final bool done;

  /// When it is due again if done at [now]: late turns are skipped, not piled up. Null when it does not repeat.
  DateTime? next(DateTime now) =>
      repeat?.after(due != null && due!.isAfter(now) ? due!.toLocal() : now);
}

class Member {
  Member(
    this.device,
    this.person,
    this.name, {
    required this.me,
    this.admin = false,
  });

  factory Member.fromJson(Map<String, dynamic> j) => Member(
    j['device'] as String,
    j['person'] as String,
    j['name'] as String,
    me: j['me'] as bool,
    admin: j['admin'] as bool? ?? false,
  );

  final String device;
  final String person;
  final String name;
  final bool me;

  /// Manages the family: invites and removes.
  final bool admin;
}

/// The family circle as this phone knows it.
class Family {
  Family({
    required this.admin,
    required this.waiting,
    required this.removed,
    required this.members,
    required this.unsent,
    this.code,
    this.lastSync,
  });

  factory Family.fromJson(Map<String, dynamic> j) => Family(
    admin: j['admin'] as bool,
    waiting: j['waiting'] as bool,
    removed: j['removed'] as bool,
    members: (j['members'] as List)
        .map((e) => Member.fromJson(e as Map<String, dynamic>))
        .toList(),
    unsent: j['unsent'] as int,
    code: j['code'] as String?,
    lastSync: j['last_sync'] == null
        ? null
        : DateTime.parse(j['last_sync'] as String),
  );

  final bool admin;
  final bool waiting;
  final bool removed;
  final List<Member> members;

  /// Changes not yet sent.
  final int unsent;

  /// The code to read to the admin while waiting.
  final String? code;
  final DateTime? lastSync;

  List<Member> get others => members.where((m) => !m.me).toList();
}

/// A device asking to join, and the code its owner must be showing.
class Joiner {
  Joiner(this.device, this.code);
  final String device;
  final String code;
}

/// What a sync brought.
class SyncReport {
  SyncReport({
    required this.added,
    required this.assigned,
    this.planned = const [],
    required this.closed,
    required this.conflicts,
    required this.waiting,
    required this.removed,
    this.outdated = false,
  });

  factory SyncReport.fromJson(Map<String, dynamic> j) => SyncReport(
    added: [
      for (final a in (j['added'] as List).cast<Map<String, dynamic>>())
        (text: a['text'] as String, by: a['by'] as String),
    ],
    assigned: (j['assigned'] as List)
        .map((e) => Note.fromJson(e as Map<String, dynamic>))
        .toList(),
    planned: [
      for (final p
          in (j['planned'] as List? ?? const []).cast<Map<String, dynamic>>())
        (
          note: Note.fromJson(p['note'] as Map<String, dynamic>),
          by: p['by'] as String,
          moved: p['moved'] as bool,
        ),
    ],
    closed: [
      for (final c in (j['closed'] as List).cast<Map<String, dynamic>>())
        (
          text: c['text'] as String,
          by: c['by'] as String,
          done: c['done'] as bool,
        ),
    ],
    conflicts: (j['conflicts'] as List).cast<String>(),
    waiting: j['waiting'] as bool,
    removed: j['removed'] as bool,
    outdated: j['outdated'] as bool? ?? false,
  );

  final List<({String text, String by})> added;
  final List<Note> assigned;

  /// Appointments another member made or moved.
  final List<({Note note, String by, bool moved})> planned;

  /// Reminders this person gave to someone, and appointments, done or deleted by another member.
  final List<({String text, String by, bool done})> closed;
  final List<String> conflicts;
  final bool waiting;
  final bool removed;

  /// Someone in the family has a newer app: nothing more arrives or leaves until this one is updated.
  final bool outdated;

  /// "Papà ha aggiunto 2 cose alla spesa", one line per person, then the reminders for you and the ones you
  /// gave that were closed. Null when nothing is new.
  String? get news {
    final by = <String, int>{};
    for (final a in added) {
      by[a.by] = (by[a.by] ?? 0) + 1;
    }
    final lines = [
      for (final e in by.entries)
        '${e.key} ha aggiunto ${e.value == 1 ? 'una cosa' : '${e.value} cose'} alla spesa.',
      for (final n in assigned) 'Nuovo promemoria per te: ${n.text}',
      for (final p in planned)
        '${p.by} ha ${p.moved ? 'spostato' : 'messo in agenda'}: ${p.note.text}, ${when(p.note.due!)}',
      for (final c in closed)
        '${c.by} ha ${c.done ? 'fatto' : 'tolto'}: ${c.text}',
    ];
    return lines.isEmpty ? null : lines.join('\n');
  }
}

/// What the rules read in a note: `at` (day and time), `day` (no time), `ask` (ambiguous) or `nothing`.
class Proposal {
  Proposal(
    this.kind, {
    this.at,
    this.day,
    this.evidence,
    this.reason,
    this.leftOut,
    this.every,
    this.unit,
  });

  /// [repeat] is how the note repeats; the date is then its first time, read from words the note may not say
  /// ("domani" for "ogni giorno"), so what is quoted is the repetition.
  factory Proposal.fromJson(
    Map<String, dynamic> j, [
    Map<String, dynamic>? repeat,
  ]) => Proposal(
    j['kind'] as String,
    // The rules write the wall-clock time the note meant ("alle dieci") at the offset of the moment of capture.
    // Reading only the wall-clock part keeps "10:00" right across a daylight-saving change in between.
    at: j['at'] == null
        ? null
        : DateTime.parse((j['at'] as String).substring(0, 19)),
    day: j['day'] == null ? null : DateTime.parse(j['day'] as String),
    evidence: (repeat ?? j)['evidence'] as String?,
    reason: j['reason'] as String?,
    leftOut: j['chosen'] as String?,
    every: repeat?['every'] as int?,
    unit: repeat?['unit'] as String?,
  );

  final String kind;
  final DateTime? at;

  /// A calendar day (local date, midnight); with `ask`, the day the rules are sure of, if any.
  final DateTime? day;
  final String? evidence;
  final String? reason;

  /// What the note does not say and the rules chose: `day` ("alle 18") or `month` ("il 15").
  final String? leftOut;

  /// The step the rules read ("ogni 2 settimane"), or null.
  final int? every;
  final String? unit;

  /// The note repeats in a way the rules cannot say: a single date would silently drop the repetition.
  bool get repeats => reason == 'recurring';

  /// The series that starts at [first]; null when the note does not repeat.
  Repeat? repeatFrom(DateTime first) =>
      unit == null ? null : Repeat(every!, unit!, first);

  /// The note says something about when, even if the rules cannot turn it into a date.
  bool get dated => kind != 'nothing';

  /// The rules read a day but no time: the time in [moment] is the app's choice, and is said to be.
  bool get timeChosen => kind == 'day';

  /// What the person did not write and the app chose, to say next to the proposal; null when nothing.
  String? get chosen => switch ((leftOut, timeChosen)) {
    ('month', true) => 'mese e ora scelti da Regìa',
    ('month', false) => 'mese scelto da Regìa',
    ('day', _) => 'giorno scelto da Regìa',
    (_, true) => 'ora scelta da Regìa',
    _ => null,
  };

  /// Where the date picker opens: the day the rules are sure of, at 09:00.
  DateTime? get hint => day?.copyWith(hour: 9);

  /// The reminder to propose: the time read, or 09:00 of the day read, or the next full hour when that has passed
  /// today. Null when the person has to choose.
  DateTime? moment(DateTime now) {
    if (kind != 'day') return at;
    final d = day!;
    final nine = DateTime(d.year, d.month, d.day, 9);
    if (nine.isAfter(now)) return nine;
    final next = DateTime(now.year, now.month, now.day, now.hour + 1);
    return DateTime(next.year, next.month, next.day) == d ? next : null;
  }
}

/// One part of a sentence that says several things, and the member it names, if exactly one.
class Part {
  Part(this.text, {this.person, this.name});

  factory Part.fromJson(Map<String, dynamic> j) {
    final who = j['assignee'] as Map<String, dynamic>?;
    return Part(
      j['text'] as String,
      person: who?['person'] as String?,
      name: who?['name'] as String?,
    );
  }

  /// Verbatim stretch of what the person said; captured on its own to be reviewed.
  final String text;
  final String? person;
  final String? name;
}

class Captured {
  Captured(this.note, this.proposal, {this.items, this.appointment});
  final Note note;
  final Proposal proposal;

  /// What the rules read as a shopping list; null when the note is not one.
  final List<String>? items;

  /// Present when the rules read an appointment: when it ends, if said (wall clock), and whether it is everyone's.
  final ({DateTime? ends, bool everyone})? appointment;
}

/// What the notes say to a question, and how it was read.
class Answer {
  Answer.fromJson(Map<String, dynamic> j)
    : found = [
        for (final f in (j['found'] as List).cast<Map<String, dynamic>>())
          (
            note: Note.fromJson(f['note'] as Map<String, dynamic>),
            at: _wall(f['at'] as String?),
          ),
      ],
      loose = j['loose'] as bool,
      what = j['what'] as String,
      mine = j['mine'] as bool,
      member = j['member'] as String?,
      from = _wall(j['from'] as String?),
      to = _wall(j['to'] as String?);

  /// The clock on the wall, as the core writes it: "2026-11-19 9:00:00.0".
  static DateTime? _wall(String? t) {
    if (t == null) return null;
    final n = [for (final p in t.split(RegExp('[- :.]'))) int.parse(p)];
    return DateTime(n[0], n[1], n[2], n[3], n[4]);
  }

  /// The notes, each with the turn asked about, or when it was done.
  final List<({Note note, DateTime? at})> found;

  /// Nothing answers the question as it was read: these only have its words.
  final bool loose;

  /// `open`, `appointments`, `done`, `to_buy`, `bought`, `late` or `undated`.
  final String what;
  final bool mine;
  final String? member;
  final DateTime? from;

  /// The first moment after the time asked about.
  final DateTime? to;

  /// How the question was read, so that a wrong reading is seen: "Impegni, giovedì 19 nov, di Anna".
  String get reading {
    final last = to?.subtract(const Duration(minutes: 1));
    return [
      switch (what) {
        'appointments' => 'Impegni',
        'done' => 'Cose fatte',
        'to_buy' => 'Da comprare',
        'bought' => 'Acquisti',
        'late' => 'In ritardo',
        'undated' => 'Note senza data',
        _ => 'Note e impegni',
      },
      if (from != null)
        day(from!) == day(last!)
            ? '${day(from!)}${to!.difference(from!).inHours < 23 ? ', dalle ${hour(from!)}' : ''}'
            : 'dal ${day(from!)} al ${day(last)}',
      if (member != null) 'di $member' else if (mine) 'per te',
    ].join(', ');
  }
}

/// An item the person usually buys again, proposed for the list. Never added without a choice.
class Suggestion {
  Suggestion({
    required this.key,
    required this.text,
    required this.everyDays,
    required this.last,
    required this.trips,
  });

  factory Suggestion.fromJson(Map<String, dynamic> j) => Suggestion(
    key: j['key'] as String,
    text: j['text'] as String,
    everyDays: j['every_days'] as int,
    last: DateTime.parse(j['last'] as String),
    trips: j['trips'] as int,
  );

  final String key;
  final String text;
  final int everyDays;

  /// A calendar day (local date, midnight).
  final DateTime last;
  final int trips;
}

/// RFC 3339 with the device's current offset: the core reads "domani" and "alle dieci" in local time.
String rfc3339(DateTime t) {
  final l = t.toLocal();
  final o = l.timeZoneOffset;
  String two(int n) => n.toString().padLeft(2, '0');
  final sign = o.isNegative ? '-' : '+';
  final offset = '$sign${two(o.inHours.abs())}:${two(o.inMinutes.abs() % 60)}';
  return '${l.year.toString().padLeft(4, '0')}-${two(l.month)}-${two(l.day)}'
      'T${two(l.hour)}:${two(l.minute)}:${two(l.second)}$offset';
}

typedef _CallC = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _FreeC = Void Function(Pointer<Utf8>);
typedef _FreeDart = void Function(Pointer<Utf8>);

/// One request to the Rust library bundled with the app, on the calling isolate.
String _native(String request, String library) {
  final lib = Platform.isIOS
      ? DynamicLibrary.process()
      : DynamicLibrary.open(library);
  final call = lib.lookupFunction<_CallC, _CallC>('regia_call');
  final free = lib.lookupFunction<_FreeC, _FreeDart>('regia_free');
  final req = request.toNativeUtf8();
  try {
    final res = call(req);
    if (res == nullptr) throw RegiaError('storage', 'no response');
    try {
      return res.toDartString();
    } finally {
      free(res);
    }
  } finally {
    malloc.free(req);
  }
}

/// The state of the encrypted backup.
class BackupStatus {
  BackupStatus({required this.setUp, required this.confirmed, this.last});

  factory BackupStatus.fromJson(Map<String, dynamic> j) => BackupStatus(
    setUp: j['set_up'] as bool,
    confirmed: j['confirmed'] as bool,
    last: j['last'] == null ? null : DateTime.parse(j['last'] as String),
  );

  /// A recovery key exists.
  final bool setUp;

  /// The person typed its code back, so backups are allowed.
  final bool confirmed;

  /// The last backup the person saved.
  final DateTime? last;
}

class Regia {
  /// [call] takes a JSON request and returns the JSON response; tests pass a fake. [slowCall] serves the requests
  /// that wait on the network.
  Regia(
    this._call, {
    DateTime Function()? clock,
    Future<String> Function(String)? slowCall,
  }) : _now = clock ?? DateTime.now,
       _slowCall = slowCall ?? ((request) async => _call(request));

  /// The Rust library bundled with the app. Network requests run on their own isolate, so the screen stays live.
  /// The contract test loads the one built for the machine it runs on, from [library], with its own [clock].
  factory Regia.native({
    String library = 'libregia_mobile.so',
    DateTime Function()? clock,
  }) => Regia(
    (request) => _native(request, library),
    clock: clock,
    slowCall: (request) => Isolate.run(() => _native(request, library)),
  );

  final String Function(String) _call;
  final Future<String> Function(String) _slowCall;
  final DateTime Function() _now;

  dynamic _send(Map<String, Object?> request) =>
      _decode(_call(jsonEncode(request)));

  Future<dynamic> _wait(Map<String, Object?> request) async =>
      _decode(await _slowCall(jsonEncode(request)));

  dynamic _decode(String response) {
    final res = jsonDecode(response) as Map<String, dynamic>;
    final error = res['error'] as Map<String, dynamic>?;
    if (error != null) {
      throw RegiaError(error['kind'] as String, error['message'] as String);
    }
    return res['ok'];
  }

  /// The device's time (tests set it).
  DateTime get now => _now();

  String get _nowText => rfc3339(_now());

  void open(String dir) => _send({'op': 'open', 'dir': dir});

  Captured capture(String text) {
    final j =
        _send({'op': 'capture', 'text': text, 'now': _nowText})
            as Map<String, dynamic>;
    return Captured(
      Note.fromJson(j['note'] as Map<String, dynamic>),
      Proposal.fromJson(
        j['proposal'] as Map<String, dynamic>,
        j['repeat'] as Map<String, dynamic>?,
      ),
      items: (j['items'] as List?)?.cast<String>(),
      appointment: switch (j['appointment'] as Map<String, dynamic>?) {
        null => null,
        final a => (
          ends: a['ends'] == null
              ? null
              : DateTime.parse((a['ends'] as String).substring(0, 19)),
          everyone: a['everyone'] as bool,
        ),
      },
    );
  }

  /// Reads [text] as one or more parts, nothing stored; each part is then captured on its own.
  List<Part> splitNote(String text) =>
      (_send({'op': 'split_note', 'text': text, 'now': _nowText}) as List)
          .map((p) => Part.fromJson(p as Map<String, dynamic>))
          .toList();

  /// Open shopping items.
  List<Note> list() => _list(_send({'op': 'list'}));

  /// "latte, pane e uova" as separate items, by the same rules as a note.
  List<String> splitItems(String text) =>
      (_send({'op': 'split_items', 'text': text}) as List).cast<String>();

  /// The person confirms that note [id] is a shopping list with [items].
  List<Note> fileToList(String id, List<String> items) => _list(
    _send({'op': 'file_to_list', 'id': id, 'items': items, 'now': _nowText}),
  );

  List<Note> addItems(List<String> items) =>
      _list(_send({'op': 'add_items', 'items': items, 'now': _nowText}));

  /// A shopping item was bought: it leaves the list and counts for the habit rules.
  Note bought(String id) => Note.fromJson(
    _send({'op': 'bought', 'id': id, 'now': _nowText}) as Map<String, dynamic>,
  );

  /// Items usually bought again and due now. A proposal, never a reminder.
  List<Suggestion> suggestions() =>
      (_send({'op': 'suggestions', 'now': _nowText}) as List)
          .map((e) => Suggestion.fromJson(e as Map<String, dynamic>))
          .toList();

  /// The day the first proposal is due (today if one is due already), or null.
  DateTime? nextSuggestion() {
    final on =
        (_send({'op': 'next_suggestion', 'now': _nowText})
                as Map<String, dynamic>)['on']
            as String?;
    return on == null ? null : DateTime.parse(on);
  }

  Note acceptSuggestion(String key) => Note.fromJson(
    _send({'op': 'accept_suggestion', 'key': key, 'now': _nowText})
        as Map<String, dynamic>,
  );

  void skipSuggestion(String key) =>
      _send({'op': 'skip_suggestion', 'key': key, 'now': _nowText});

  Note confirm(String id, DateTime due) => Note.fromJson(
    _send({'op': 'confirm', 'id': id, 'due': rfc3339(due), 'now': _nowText})
        as Map<String, dynamic>,
  );

  Note cancel(String id) => Note.fromJson(
    _send({'op': 'cancel', 'id': id, 'now': _nowText}) as Map<String, dynamic>,
  );

  /// Marks a note as done; one that repeats stays open and moves to its next time.
  Note complete(String id) {
    final next = notes().where((n) => n.id == id).firstOrNull?.next(now);
    return Note.fromJson(
      _send({
            'op': 'complete',
            'id': id,
            'next': next == null ? null : rfc3339(next),
            'now': _nowText,
          })
          as Map<String, dynamic>,
    );
  }

  /// Sets how a note with a confirmed date repeats, or stops it with null.
  Note repeat(String id, Repeat? r) => Note.fromJson(
    _send({
          'op': 'repeat',
          'id': id,
          'repeat': r == null
              ? null
              : {'every': r.every, 'unit': r.unit, 'from': rfc3339(r.from)},
          'now': _nowText,
        })
        as Map<String, dynamic>,
  );

  /// Undoes a choice: a done, bought or discarded note or item is open again; [n], as it was before, says which
  /// time a note that repeats goes back to.
  Note reopen(Note n) => Note.fromJson(
    _send({
          'op': 'reopen',
          'id': n.id,
          'due': n.repeat == null ? null : rfc3339(n.due!),
          'now': _nowText,
        })
        as Map<String, dynamic>,
  );

  /// Confirms that note [id] is an appointment. [who] is null for this person alone, "family" for everyone, or a person.
  Note plan(
    String id,
    DateTime starts, {
    DateTime? ends,
    String? who,
    List<int> notices = const [],
  }) => Note.fromJson(
    _send({
          'op': 'plan',
          'id': id,
          'starts': rfc3339(starts),
          'ends': ends == null ? null : rfc3339(ends),
          'who': who,
          'notices': notices,
          'now': _nowText,
        })
        as Map<String, dynamic>,
  );

  /// Chooses when to be reminded of a note, in minutes before its date.
  Note setNotices(String id, List<int> notices) => Note.fromJson(
    _send({'op': 'notices', 'id': id, 'notices': notices, 'now': _nowText})
        as Map<String, dynamic>,
  );

  /// Corrects the words of an open note; its date and assignee stay.
  Note edit(String id, String text) => Note.fromJson(
    _send({'op': 'edit', 'id': id, 'text': text, 'now': _nowText})
        as Map<String, dynamic>,
  );

  /// The title and the dates of a photographed sheet, or null when no line says when.
  String? gist(List<({String text, int height})> lines) =>
      _send({
            'op': 'gist',
            'lines': [
              for (final l in lines) [l.text, l.height],
            ],
            'now': _nowText,
          })
          as String?;

  /// Answers a question with the notes of this phone.
  Answer ask(String text) => Answer.fromJson(
    _send({'op': 'ask', 'text': text, 'now': _nowText}) as Map<String, dynamic>,
  );

  /// What the person first wrote, when the note was corrected since; null otherwise.
  String? original(String id) => _send({'op': 'original', 'id': id}) as String?;

  /// The last notes done, newest first.
  List<Note> done() => _list(_send({'op': 'done'}));

  /// The notes discarded in the last 30 days, newest first; [reopen] brings one back.
  List<Note> bin() => _list(_send({'op': 'bin', 'now': _nowText}));

  /// Deletes for good what was discarded more than 30 days ago.
  void emptyBin() => _send({'op': 'empty_bin', 'now': _nowText});

  /// Null when this phone has no family.
  Family? family() {
    final j = _send({'op': 'family'}) as Map<String, dynamic>?;
    return j == null ? null : Family.fromJson(j);
  }

  Future<void> createFamily(String relay, String key, String name) =>
      _wait({'op': 'create_family', 'relay': relay, 'key': key, 'name': name});

  /// A single-use invite code to send to one person.
  Future<String> invite() async => await _wait({'op': 'invite'}) as String;

  /// Returns the code to read to the admin.
  Future<String> joinFamily(String code) async =>
      await _wait({'op': 'join_family', 'code': code}) as String;

  Future<List<Joiner>> pendingMembers() async => [
    for (final j
        in (await _wait({'op': 'pending_members'}) as List)
            .cast<Map<String, dynamic>>())
      Joiner(j['device'] as String, j['code'] as String),
  ];

  Future<void> approveMember(String device, String name) => _wait({
    'op': 'approve_member',
    'device': device,
    'name': name,
    'now': _nowText,
  });

  Future<void> removeMember(String device) =>
      _wait({'op': 'remove_member', 'device': device, 'now': _nowText});

  /// Lets another member manage the family too, or no longer.
  Future<void> manageMember(String device, {required bool admin}) => _wait({
    'op': 'manage_member',
    'device': device,
    'admin': admin,
    'now': _nowText,
  });

  /// Deletes the family from its server; only who manages it can.
  Future<void> deleteFamily() => _wait({'op': 'delete_family'});

  void leaveFamily() => _send({'op': 'leave_family'});

  /// Confirms the reminder and gives it to a member: only they are reminded.
  Note assign(String id, String person, DateTime due) => Note.fromJson(
    _send({
          'op': 'assign',
          'id': id,
          'person': person,
          'due': rfc3339(due),
          'now': _nowText,
        })
        as Map<String, dynamic>,
  );

  Future<SyncReport> syncFamily() async => SyncReport.fromJson(
    await _wait({'op': 'sync', 'now': _nowText}) as Map<String, dynamic>,
  );

  BackupStatus backupStatus() => BackupStatus.fromJson(
    _send({'op': 'backup_status'}) as Map<String, dynamic>,
  );

  /// A new recovery code, to show once and never keep.
  String backupSetup() => _send({'op': 'backup_setup'}) as String;

  /// Allows backups when [code] is the one just made.
  void backupConfirm(String code) =>
      _send({'op': 'backup_confirm', 'code': code});

  /// Writes the sealed backup to [path].
  void backupTo(String path) => _send({'op': 'backup_to', 'path': path});

  /// The file is where the person wants it: this is the last backup.
  void backupSaved() => _send({'op': 'backup_saved', 'now': _nowText});

  /// Restores the backup at [path] into an empty store.
  void restore(String path, String code) =>
      _send({'op': 'restore', 'path': path, 'code': code});

  List<Note> notes() => _list(_send({'op': 'notes'}));

  List<Note> reminders() => _list(_send({'op': 'reminders', 'now': _nowText}));

  List<Note> _list(dynamic j) =>
      (j as List).map((e) => Note.fromJson(e as Map<String, dynamic>)).toList();
}
