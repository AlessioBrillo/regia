// The Rust core (crate `regia-mobile`) through one C function: JSON in, JSON out.
import 'dart:convert';
import 'dart:ffi';
import 'dart:io' show Platform;

import 'package:ffi/ffi.dart';

/// A refusal from the core. [kind] is stable and mapped to Italian in the UI; [message] is English detail.
class RegiaError implements Exception {
  RegiaError(this.kind, this.message);
  final String kind;
  final String message;

  @override
  String toString() => 'RegiaError($kind): $message';
}

class Note {
  Note({
    required this.id,
    required this.text,
    required this.due,
    required this.dueConfirmed,
    required this.notificationId,
  });

  factory Note.fromJson(Map<String, dynamic> j) => Note(
    id: j['id'] as String,
    text: j['text'] as String,
    due: j['due'] == null ? null : DateTime.parse(j['due'] as String),
    dueConfirmed: j['due_confirmed'] as bool,
    notificationId: j['notification_id'] as int,
  );

  final String id;
  final String text;

  /// An absolute instant; show it with `toLocal()`.
  final DateTime? due;
  final bool dueConfirmed;
  final int notificationId;
}

/// What the rules read in a note: `at` (day and time), `day` (no time), `ask` (ambiguous) or `nothing`.
class Proposal {
  Proposal(this.kind, {this.at, this.day, this.evidence, this.reason});

  factory Proposal.fromJson(Map<String, dynamic> j) => Proposal(
    j['kind'] as String,
    // The rules write the wall-clock time the note meant ("alle dieci") at the offset of the moment of capture.
    // Reading only the wall-clock part keeps "10:00" right across a daylight-saving change in between.
    at: j['at'] == null
        ? null
        : DateTime.parse((j['at'] as String).substring(0, 19)),
    day: j['day'] == null ? null : DateTime.parse(j['day'] as String),
    evidence: j['evidence'] as String?,
    reason: j['reason'] as String?,
  );

  final String kind;
  final DateTime? at;

  /// A calendar day (local date, midnight).
  final DateTime? day;
  final String? evidence;
  final String? reason;
}

class Captured {
  Captured(this.note, this.proposal, {this.items});
  final Note note;
  final Proposal proposal;

  /// What the rules read as a shopping list; null when the note is not one.
  final List<String>? items;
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

class Regia {
  /// [call] takes a JSON request and returns the JSON response; tests pass a fake.
  Regia(this._call, {DateTime Function()? clock})
    : _now = clock ?? DateTime.now;

  /// The Rust library bundled with the app.
  factory Regia.native() {
    final lib = Platform.isIOS
        ? DynamicLibrary.process()
        : DynamicLibrary.open('libregia_mobile.so');
    final call = lib.lookupFunction<_CallC, _CallC>('regia_call');
    final free = lib.lookupFunction<_FreeC, _FreeDart>('regia_free');
    return Regia((request) {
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
    });
  }

  final String Function(String) _call;
  final DateTime Function() _now;

  dynamic _send(Map<String, Object?> request) {
    final res = jsonDecode(_call(jsonEncode(request))) as Map<String, dynamic>;
    final error = res['error'] as Map<String, dynamic>?;
    if (error != null) {
      throw RegiaError(error['kind'] as String, error['message'] as String);
    }
    return res['ok'];
  }

  String get _nowText => rfc3339(_now());

  void open(String dir) => _send({'op': 'open', 'dir': dir});

  Captured capture(String text) {
    final j =
        _send({'op': 'capture', 'text': text, 'now': _nowText})
            as Map<String, dynamic>;
    return Captured(
      Note.fromJson(j['note'] as Map<String, dynamic>),
      Proposal.fromJson(j['proposal'] as Map<String, dynamic>),
      items: (j['items'] as List?)?.cast<String>(),
    );
  }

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

  Note complete(String id) => Note.fromJson(
    _send({'op': 'complete', 'id': id, 'now': _nowText})
        as Map<String, dynamic>,
  );

  List<Note> notes() => _list(_send({'op': 'notes'}));

  List<Note> reminders() => _list(_send({'op': 'reminders', 'now': _nowText}));

  List<Note> _list(dynamic j) =>
      (j as List).map((e) => Note.fromJson(e as Map<String, dynamic>)).toList();
}
