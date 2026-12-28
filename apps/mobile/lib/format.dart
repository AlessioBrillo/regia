// Words and dates the screens share: the core's refusals in Italian, and a day or a moment as people say it.
import 'agenda.dart';
import 'regia.dart';

/// Italian words for the core's refusals.
String describe(RegiaError e) => switch (e.kind) {
  'blank' => 'Scrivi qualcosa prima.',
  'canary' => 'Questa nota contiene un marcatore di prova e non viene salvata.',
  'not_future' => "L'orario è già passato: scegline uno futuro.",
  'not_found' => 'Nota non trovata: forse è già stata chiusa.',
  'corrupt' =>
    'Archivio danneggiato: nessuna modifica viene salvata finché non è riparato.',
  'storage' => 'Errore di salvataggio sul telefono.',
  'offline' =>
    'Il server di famiglia non risponde. Riprovo più tardi: non si perde nulla.',
  'family_invalid' => switch (e.message) {
    final m when m.contains('relay address') =>
      "L'indirizzo del server deve iniziare con https://",
    final m when m.contains('invite code') =>
      "Il codice di invito non è completo: copialo di nuovo.",
    final m when m.contains('already yours') =>
      'Questo nome è già il tuo: scegline un altro.',
    final m when m.contains('name') =>
      'Scrivi un nome, al massimo di 30 caratteri.',
    _ => 'Controlla i dati inseriti.',
  },
  'wrong_key' => 'La chiave di creazione non è quella del server.',
  'used_invite' => 'Questo invito è scaduto o già usato: chiedine un altro.',
  'removed' => 'Questo telefono non fa più parte della famiglia.',
  'stale' => 'La famiglia è appena cambiata: guarda com\'è ora e riprova.',
  'waiting' => 'Manca ancora l\'approvazione.',
  _ => 'Errore (${e.kind}).',
};

const _days = ['lun', 'mar', 'mer', 'gio', 'ven', 'sab', 'dom'];
const _months = [
  'gen',
  'feb',
  'mar',
  'apr',
  'mag',
  'giu',
  'lug',
  'ago',
  'set',
  'ott',
  'nov',
  'dic',
];

String day(DateTime t) {
  final l = t.toLocal();
  return '${_days[l.weekday - 1]} ${l.day} ${_months[l.month - 1]}';
}

String hour(DateTime t) {
  final l = t.toLocal();
  return '${l.hour.toString().padLeft(2, '0')}:${l.minute.toString().padLeft(2, '0')}';
}

String when(DateTime t) => '${day(t)}, ${hour(t)}';

/// "1 ora prima", "la sera prima alle 20:00", for something that starts at [start].
String noticeLabel(int minutes, DateTime start) {
  if (minutes == 0) return "all'ora esatta";
  final at = start.toLocal().subtract(Duration(minutes: minutes));
  if (at.hour == 20 && at.minute == 0 && minutes > 180) {
    return 'la sera prima alle 20:00';
  }
  return switch (minutes) {
    60 => '1 ora prima',
    1440 => 'il giorno prima',
    _ when minutes % 1440 == 0 => '${minutes ~/ 1440} giorni prima',
    _ when minutes % 60 == 0 => '${minutes ~/ 60} ore prima',
    _ => '$minutes minuti prima',
  };
}

/// When to announce an appointment at [start], as proposed: an hour before, and the evening before when it is before
/// nine. What has already passed at [now] is left out: then it is announced when it starts.
List<int> usualNotices(DateTime start, DateTime now) {
  final s = start.toLocal();
  final evening = DateTime(s.year, s.month, s.day - 1, 20);
  return [
    if (s.hour < 9) s.difference(evening).inMinutes,
    60,
  ].where((m) => s.subtract(Duration(minutes: m)).isAfter(now)).toList();
}

/// The home page's groups, in the order shown. Notes come from the core with the soonest first, and stay so.
/// What others have to do is apart: it is not this person's to do. An appointment stays with its day, whoever goes, and
/// leaves the page once it is over.
Map<String, List<Note>> agenda(List<Note> notes, DateTime now) {
  final groups = {
    for (final t in const [
      'In ritardo',
      'Oggi',
      'Domani',
      'Più avanti',
      'Senza data',
      'Affidati ad altri',
    ])
      t: <Note>[],
  };
  final tomorrow = DateTime(now.year, now.month, now.day + 1);
  final after = DateTime(now.year, now.month, now.day + 2);
  final left = [
    for (final n in notes)
      if (!isOver(n, now)) (n, currentOf(n, now)),
  ];
  // The soonest first also among those that repeat; what has no date stays last.
  final order = {for (final (i, (n, _)) in left.indexed) n: i};
  left.sort((a, b) {
    final (x, y) = (a.$2, b.$2);
    if (x == null || y == null || x == y) {
      return x == null && y != null
          ? 1
          : y == null && x != null
          ? -1
          : order[a.$1]!.compareTo(order[b.$1]!);
    }
    return x.compareTo(y);
  });
  for (final (n, due) in left) {
    final group = !n.mine && n.appointment == null
        ? 'Affidati ad altri'
        : due == null
        ? 'Senza data'
        : due.isBefore(now) && n.appointment == null
        ? 'In ritardo'
        : due.isBefore(tomorrow)
        ? 'Oggi'
        : due.isBefore(after)
        ? 'Domani'
        : 'Più avanti';
    groups[group]!.add(n);
  }
  return groups..removeWhere((_, n) => n.isEmpty);
}
