// Text from and to other apps, through the system share sheet (MVP-9), and the text of a photo, read on the phone (MVP-11). What comes in is untrusted: it only fills the
// capture field, and the person decides whether to send it.
import 'package:flutter/services.dart';

import 'format.dart';
import 'regia.dart';

/// The longest text taken from another app: a long message, not a document.
const maxShared = 2000;

/// The system side of sharing, or a fake in tests.
class ShareBridge {
  ShareBridge({
    required this.take,
    required this.send,
    required this.listen,
    required this.camera,
    required this.choose,
  });

  /// What arrived, once: a text, or the lines of a picture; null when there is nothing.
  final Future<Shared?> Function() take;

  /// Opens the camera, or the choice of a picture. What comes back arrives like a shared one.
  final Future<void> Function() camera;
  final Future<void> Function() choose;

  /// Opens the system sheet: the person chooses the app and who gets the text.
  final Future<void> Function(String text) send;

  /// Calls back when a text arrives while the app is running.
  final void Function(void Function()? onArrived) listen;
}

/// One line of a photographed sheet, and how tall it is.
typedef Line = ({String text, int height});

/// What arrived from outside: a text, or the lines of a picture.
class Shared {
  Shared.text(String this.text) : lines = const [];
  Shared.picture(this.lines) : text = null;

  final String? text;
  final List<Line> lines;
}

/// The bridge to `MainActivity`. Android only.
ShareBridge nativeShare() {
  const channel = MethodChannel('regia/share');
  return ShareBridge(
    take: () async => switch (await channel.invokeMethod<Object>('take')) {
      final String text => Shared.text(text),
      final List<Object?> lines => Shared.picture([
        for (final l in lines.cast<Map<Object?, Object?>>())
          (text: l['text']! as String, height: l['height']! as int),
      ]),
      _ => null,
    },
    camera: () => channel.invokeMethod<void>('camera'),
    choose: () => channel.invokeMethod<void>('choose'),
    send: (text) => channel.invokeMethod<void>('send', text),
    listen: (onArrived) => channel.setMethodCallHandler(
      onArrived == null ? null : (_) async => onArrived(),
    ),
  );
}

/// The date and sender a chat app puts before each message when several are copied together, like
/// "[24/12, 10:15] Anna: " or "[10:15, 24/12/2026] Anna: ". Its comma would split the sentence.
final _stamp = RegExp(
  r'^\[(?=[^\]\n]*\d:\d\d)[\d/.:, APM]+\] [^:\n]{1,60}: ',
  multiLine: true,
  caseSensitive: false,
);

/// [raw] ready for the capture field: without chat stamps and at most [maxShared] characters. `cut` says whether
/// something was left out.
({String text, bool cut}) cleanShared(String raw) {
  final text = raw.replaceAll('\r\n', '\n').replaceAll(_stamp, '').trim();
  final runes = text.runes;
  return runes.length <= maxShared
      ? (text: text, cut: false)
      : (text: String.fromCharCodes(runes.take(maxShared)), cut: true);
}

/// What someone without the app reads: the words, and the date if a person confirmed it.
String messageFor(Note n) => [
  n.text,
  if (n.due != null && n.dueConfirmed)
    n.repeat == null ? when(n.due!) : '${n.repeat!.label}, dal ${when(n.due!)}',
].join('\n');
