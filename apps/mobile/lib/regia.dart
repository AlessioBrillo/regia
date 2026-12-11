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
  Captured(this.note, this.proposal);
  final Note note;
  final Proposal proposal;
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
    );
  }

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
