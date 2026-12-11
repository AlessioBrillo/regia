// Regìa MVP-1: write or dictate a note, confirm the reminder the rules propose, get notified.
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:path_provider/path_provider.dart';

import 'regia.dart';
import 'reminders.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final regia = Regia.native();
  final dir = await getApplicationSupportDirectory();
  String? startError;
  try {
    regia.open('${dir.path}/regia');
  } on RegiaError catch (e) {
    startError = describe(e);
  }
  final reminders = Reminders();
  try {
    await reminders.init();
  } on Object {
    // Notifications unavailable: notes still work, and every sync reports what it could not schedule.
  }
  runApp(
    RegiaApp(
      regia: regia,
      sync: reminders.sync,
      askExact: reminders.askExact,
      startError: startError,
    ),
  );
}

/// Italian words for the core's refusals.
String describe(RegiaError e) => switch (e.kind) {
  'blank' => 'Scrivi qualcosa prima.',
  'canary' => 'Questa nota contiene un marcatore di prova e non viene salvata.',
  'not_future' => "L'orario è già passato: scegline uno futuro.",
  'not_found' => 'Nota non trovata: forse è già stata chiusa.',
  'corrupt' =>
    'Archivio danneggiato: nessuna modifica viene salvata finché non è riparato.',
  'storage' => 'Errore di salvataggio sul telefono.',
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

class RegiaApp extends StatelessWidget {
  const RegiaApp({
    super.key,
    required this.regia,
    required this.sync,
    this.askExact,
    this.startError,
  });

  final Regia regia;
  final Future<void> Function()? askExact;
  final Future<void> Function(List<Note>) sync;
  final String? startError;

  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'Regìa',
    theme: ThemeData(colorSchemeSeed: Colors.teal, useMaterial3: true),
    locale: const Locale('it'),
    supportedLocales: const [Locale('it'), Locale('en')],
    localizationsDelegates: GlobalMaterialLocalizations.delegates,
    home: startError == null
        ? HomePage(regia: regia, sync: sync, askExact: askExact)
        : Scaffold(
            body: Center(
              child: Padding(
                padding: const EdgeInsets.all(24),
                child: Text(startError!, textAlign: TextAlign.center),
              ),
            ),
          ),
  );
}

class HomePage extends StatefulWidget {
  const HomePage({
    super.key,
    required this.regia,
    required this.sync,
    this.askExact,
  });

  final Regia regia;
  final Future<void> Function()? askExact;
  final Future<void> Function(List<Note>) sync;

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final _input = TextEditingController();
  List<Note> _notes = [];

  Regia get _regia => widget.regia;

  @override
  void initState() {
    super.initState();
    _refresh();
  }

  @override
  void dispose() {
    _input.dispose();
    super.dispose();
  }

  /// Reloads the list and reschedules every reminder from the core.
  Future<void> _refresh() async {
    final ok = await _guard(() {
      setState(() => _notes = _regia.notes());
      return true;
    });
    if (ok != true) return;
    final due = await _guard(() => _regia.reminders());
    if (due == null) return;
    try {
      await widget.sync(due);
    } on Object {
      _say("Alcuni promemoria non sono stati programmati: riapri l'app.");
    }
  }

  /// Runs [action]; a refusal from the core becomes a message, never a crash.
  Future<T?> _guard<T>(T Function() action) async {
    try {
      final r = action();
      return r is Future ? await r : r;
    } on RegiaError catch (e) {
      _say(describe(e));
      return null;
    }
  }

  void _say(String text) {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(text)));
  }

  Future<void> _capture() async {
    final text = _input.text;
    final captured = await _guard(() => _regia.capture(text));
    if (captured == null) return;
    _input.clear();
    await _refresh();
    if (mounted) await _review(captured);
  }

  /// Shows what the rules read and lets the person decide. Nothing is reminded without a confirmation here.
  Future<void> _review(Captured c) async {
    final p = c.proposal;
    final (String title, String detail) = switch (p.kind) {
      'at' => ('Ti ricordo ${when(p.at!)}?', 'Ho letto: «${p.evidence}»'),
      'day' => ('${day(p.day!)}: a che ora?', 'Ho letto: «${p.evidence}»'),
      'ask' => ('Data poco chiara', 'Scegli tu giorno e ora.'),
      _ => (
        'Nessuna data trovata',
        'La nota resta in elenco senza promemoria.',
      ),
    };
    final choice = await showModalBottomSheet<String>(
      context: context,
      builder: (context) => SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(c.note.text, style: Theme.of(context).textTheme.bodyLarge),
              const SizedBox(height: 12),
              Text(title, style: Theme.of(context).textTheme.titleMedium),
              Text(detail),
              const SizedBox(height: 16),
              Wrap(
                alignment: WrapAlignment.end,
                spacing: 8,
                children: [
                  TextButton(
                    onPressed: () => Navigator.pop(context, 'discard'),
                    child: const Text('Elimina nota'),
                  ),
                  TextButton(
                    onPressed: () => Navigator.pop(context, 'keep'),
                    child: const Text('Solo nota'),
                  ),
                  if (p.kind == 'at')
                    OutlinedButton(
                      onPressed: () => Navigator.pop(context, 'pick'),
                      child: const Text('Cambia'),
                    ),
                  FilledButton(
                    onPressed: () => Navigator.pop(
                      context,
                      p.kind == 'at' ? 'confirm' : 'pick',
                    ),
                    child: Text(p.kind == 'at' ? 'Conferma' : 'Scegli quando'),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
    switch (choice) {
      case 'confirm':
        await _confirm(c.note.id, p.at!);
      case 'pick':
        final start = p.at ?? p.day?.add(const Duration(hours: 9));
        final due = await _pickDateTime(start);
        if (due != null) await _confirm(c.note.id, due);
      case 'discard':
        await _guard(() => _regia.cancel(c.note.id));
        await _refresh();
    }
  }

  Future<void> _confirm(String id, DateTime due) async {
    final note = await _guard(() => _regia.confirm(id, due));
    if (note != null) {
      try {
        await widget.askExact?.call();
      } on Object {
        // Inexact alarms still deliver.
      }
    }
    await _refresh();
    if (note != null) _say('Promemoria: ${when(note.due!)}');
  }

  /// Day then time; a day proposed without a time starts at 09:00, like the CLI.
  Future<DateTime?> _pickDateTime(DateTime? start) async {
    final now = DateTime.now();
    final initial = (start != null && start.isAfter(now))
        ? start.toLocal()
        : now.add(const Duration(hours: 1));
    final date = await showDatePicker(
      context: context,
      initialDate: initial,
      firstDate: DateTime(now.year, now.month, now.day),
      lastDate: now.add(const Duration(days: 3650)),
    );
    if (date == null || !mounted) return null;
    final time = await showTimePicker(
      context: context,
      initialTime: TimeOfDay.fromDateTime(initial),
    );
    if (time == null) return null;
    return DateTime(date.year, date.month, date.day, time.hour, time.minute);
  }

  Future<void> _actions(Note n) async {
    final choice = await showModalBottomSheet<String>(
      context: context,
      builder: (context) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            ListTile(
              leading: const Icon(Icons.alarm),
              title: Text(
                n.dueConfirmed ? 'Cambia promemoria' : 'Imposta promemoria',
              ),
              onTap: () => Navigator.pop(context, 'pick'),
            ),
            ListTile(
              leading: const Icon(Icons.check),
              title: const Text('Fatto'),
              onTap: () => Navigator.pop(context, 'done'),
            ),
            ListTile(
              leading: const Icon(Icons.delete_outline),
              title: const Text('Elimina'),
              onTap: () => Navigator.pop(context, 'discard'),
            ),
          ],
        ),
      ),
    );
    switch (choice) {
      case 'pick':
        final due = await _pickDateTime(n.due);
        if (due != null) await _confirm(n.id, due);
      case 'done':
        await _guard(() => _regia.complete(n.id));
        await _refresh();
      case 'discard':
        await _guard(() => _regia.cancel(n.id));
        await _refresh();
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Regìa')),
    body: _notes.isEmpty
        ? const Center(child: Text('Nessuna nota aperta.'))
        : ListView.builder(
            itemCount: _notes.length,
            itemBuilder: (context, i) {
              final n = _notes[i];
              return ListTile(
                leading: Checkbox(
                  value: false,
                  semanticLabel: 'Segna come fatto',
                  onChanged: (_) async {
                    await _guard(() => _regia.complete(n.id));
                    await _refresh();
                  },
                ),
                title: Text(n.text),
                subtitle: n.due == null
                    ? null
                    : Text(
                        n.dueConfirmed
                            ? when(n.due!)
                            : '${when(n.due!)} · da confermare',
                      ),
                trailing: n.dueConfirmed
                    ? const Icon(
                        Icons.notifications_active,
                        semanticLabel: 'Promemoria attivo',
                      )
                    : null,
                onTap: () => _actions(n),
              );
            },
          ),
    // In the bottom bar, so a message appears above the field instead of covering it; lifted above the keyboard.
    bottomNavigationBar: Padding(
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: SafeArea(
        child: Padding(
          padding: const EdgeInsets.fromLTRB(12, 4, 4, 8),
          child: Row(
            children: [
              Expanded(
                child: TextField(
                  controller: _input,
                  minLines: 1,
                  maxLines: 4,
                  textCapitalization: TextCapitalization.sentences,
                  decoration: const InputDecoration(
                    hintText: 'Scrivi o detta col microfono della tastiera…',
                    border: OutlineInputBorder(),
                  ),
                ),
              ),
              IconButton(
                icon: const Icon(Icons.send),
                tooltip: 'Salva nota',
                onPressed: _capture,
              ),
            ],
          ),
        ),
      ),
    ),
  );
}
