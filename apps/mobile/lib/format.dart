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
  'family_invalid' => 'Controlla i dati inseriti (${e.message}).',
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
