// Words and dates the screens share: the core's refusals in Italian, and a day or a moment as people say it.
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

String when(DateTime t) {
  final l = t.toLocal();
  return '${day(l)}, ${l.hour.toString().padLeft(2, '0')}:${l.minute.toString().padLeft(2, '0')}';
}

/// The home page's groups, in the order shown. Notes come from the core with the soonest first, and stay so.
/// What others have to do is apart: it is not this person's to do.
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
  for (final n in notes) {
    final due = n.due?.toLocal();
    final group = !n.mine
        ? 'Affidati ad altri'
        : due == null
        ? 'Senza data'
        : due.isBefore(now)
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
