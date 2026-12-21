// Regìa: write or dictate a note, confirm the reminder the rules propose, get notified. MVP-2 adds a shopping list
// that proposes (never adds) what you usually buy again. MVP-3 shares that list and assigned reminders in a family.
// MVP-4 keeps the family in sync with the app closed and says when you are near a saved shop.
import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:path_provider/path_provider.dart';

import 'background.dart';
import 'family.dart';
import 'places.dart';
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
  // A marker next to the core's directory, not inside it: the core owns what is in there.
  final seen = File('${dir.path}/onboarded');
  runApp(
    RegiaApp(
      regia: regia,
      sync: reminders.sync,
      askExact: reminders.askExact,
      places: nativePlaces(),
      planSync: (inFamily) => planBackgroundSync(inFamily: inFamily),
      startError: startError,
      showOnboarding: !seen.existsSync(),
      onOnboarded: () => seen.writeAsStringSync('1'),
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

/// What a person reads before the first use: what it does, where the data is, what not to write.
class Onboarding extends StatelessWidget {
  const Onboarding({super.key, required this.onDone});

  final VoidCallback onDone;

  @override
  Widget build(BuildContext context) => Scaffold(
    body: SafeArea(
      child: ListView(
        padding: const EdgeInsets.all(24),
        children: [
          Text(
            'Benvenuto in Regìa',
            style: Theme.of(context).textTheme.headlineSmall,
          ),
          const SizedBox(height: 16),
          const Text(
            'Scrivi o detta quello che ti viene in mente: appuntamenti, cose da fare, spesa. '
            'Regìa propone una data o una lista, ma decidi sempre tu.',
          ),
          const SizedBox(height: 12),
          const Text(
            'Tutto resta su questo telefono: niente account, niente cloud. Se crei una famiglia, la spesa e i '
            'promemoria che assegni passano, cifrati, dal vostro server di casa. Non c\'è nessun backup: '
            'se cambi telefono o disinstalli l\'app, i dati si perdono.',
          ),
          const SizedBox(height: 12),
          const Text(
            'In famiglia, Regìa si sincronizza anche ad app chiusa. Se salvi un negozio, ti avvisa quando ci passi '
            'vicino e in lista c\'è qualcosa: la posizione resta su questo telefono.',
          ),
          const SizedBox(height: 12),
          const Text(
            'Non scrivere dati su salute, minori, soldi e conti, password o codici, documenti d\'identità.',
          ),
          const SizedBox(height: 12),
          const Text(
            'Consenti le notifiche (e, se Android lo chiede, «Sveglie e promemoria»): '
            'servono perché i promemoria arrivino in orario.',
          ),
          const SizedBox(height: 24),
          FilledButton(onPressed: onDone, child: const Text('Ho capito')),
        ],
      ),
    ),
  );
}

class RegiaApp extends StatefulWidget {
  const RegiaApp({
    super.key,
    required this.regia,
    required this.sync,
    this.askExact,
    this.places,
    this.planSync,
    this.startError,
    this.showOnboarding = false,
    this.onOnboarded,
  });

  final Regia regia;
  final Future<void> Function()? askExact;
  final Future<void> Function(List<Note>, [Nudge?]) sync;

  /// Saved shops and the background family sync; null where the phone features are not there (tests).
  final PlaceStore? places;
  final Future<void> Function(bool inFamily)? planSync;
  final String? startError;
  final bool showOnboarding;
  final VoidCallback? onOnboarded;

  @override
  State<RegiaApp> createState() => _RegiaAppState();
}

class _RegiaAppState extends State<RegiaApp> {
  late bool _onboarding = widget.showOnboarding;

  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'Regìa',
    theme: ThemeData(colorSchemeSeed: Colors.teal, useMaterial3: true),
    locale: const Locale('it'),
    supportedLocales: const [Locale('it'), Locale('en')],
    localizationsDelegates: GlobalMaterialLocalizations.delegates,
    home: widget.startError != null
        ? Scaffold(
            body: Center(
              child: Padding(
                padding: const EdgeInsets.all(24),
                child: Text(widget.startError!, textAlign: TextAlign.center),
              ),
            ),
          )
        : _onboarding
        ? Onboarding(
            onDone: () {
              widget.onOnboarded?.call();
              setState(() => _onboarding = false);
            },
          )
        : HomePage(
            regia: widget.regia,
            sync: widget.sync,
            askExact: widget.askExact,
            places: widget.places,
            planSync: widget.planSync,
          ),
  );
}

class HomePage extends StatefulWidget {
  const HomePage({
    super.key,
    required this.regia,
    required this.sync,
    this.askExact,
    this.places,
    this.planSync,
  });

  final Regia regia;
  final Future<void> Function()? askExact;
  final Future<void> Function(List<Note>, [Nudge?]) sync;
  final PlaceStore? places;
  final Future<void> Function(bool inFamily)? planSync;

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage>
    with SingleTickerProviderStateMixin {
  final _input = TextEditingController();
  late final _tabs = TabController(length: 3, vsync: this)
    ..addListener(() => setState(() {}));
  List<Note> _notes = [];
  List<Note> _items = [];
  List<Suggestion> _suggestions = [];
  Family? _family;
  bool _syncing = false;
  bool? _planned;
  late final AppLifecycleListener _lifecycle;

  Regia get _regia => widget.regia;

  @override
  void initState() {
    super.initState();
    _lifecycle = AppLifecycleListener(onResume: _syncFamily);
    _refresh().then((_) => _syncFamily());
  }

  @override
  void dispose() {
    _lifecycle.dispose();
    _tabs.dispose();
    _input.dispose();
    super.dispose();
  }

  /// Reloads both lists and reschedules every reminder and the nudge from the core.
  Future<void> _refresh() async {
    final ok = await _guard(() {
      final notes = _regia.notes();
      final items = _regia.list();
      final suggestions = _regia.suggestions();
      final family = _regia.family();
      setState(() {
        _family = family;
        _notes = notes;
        _items = items;
        _suggestions = suggestions;
      });
      return true;
    });
    if (ok != true) return;
    await _planBackground();
    final due = await _guard(() => _regia.reminders());
    if (due == null) return;
    final nudge = await _guard(() => nudgeFor(_regia.nextSuggestion()));
    try {
      await widget.sync(due, nudge);
    } on Object {
      _say("Alcuni promemoria non sono stati programmati: riapri l'app.");
    }
  }

  /// The periodic sync runs only while this phone is in a family; asked again only when that changes.
  Future<void> _planBackground() async {
    final inFamily = _family != null && !_family!.removed;
    if (_planned == inFamily || widget.planSync == null) return;
    try {
      await widget.planSync!(inFamily);
      _planned = inFamily;
    } on Object {
      // The system refused the job: the app still syncs when it is open.
    }
  }

  /// Sends and receives the family's changes, then shows what arrived. Silent when offline unless [say].
  Future<void> _syncFamily({bool say = false}) async {
    if (_family == null || _syncing) return;
    _syncing = true;
    try {
      final report = await _regia.syncFamily();
      if (!mounted) return;
      await _refresh();
      final lines = [
        ?report.news,
        for (final c in report.conflicts)
          '«$c»: cambiato da due persone, vale l\'ultima modifica.',
        if (report.removed) 'Non fai più parte della famiglia.',
      ];
      if (lines.isNotEmpty) _say(lines.join('\n'));
    } on RegiaError catch (e) {
      if (say) _say(describe(e));
    } finally {
      _syncing = false;
    }
  }

  /// After a change made here: show it, then send it.
  Future<void> _changed() async {
    await _refresh();
    await _syncFamily();
  }

  Future<void> _familyChanged() async {
    await _refresh();
    await _syncFamily(say: true);
  }

  /// Who a reminder is for, asked only when there is someone else. Null: the sheet was dismissed.
  Future<String?> _who() async {
    final others = _family?.others ?? const <Member>[];
    if (others.isEmpty) return '';
    return showModalBottomSheet<String>(
      context: context,
      builder: (context) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const ListTile(title: Text('Per chi è?')),
            ListTile(
              leading: const Icon(Icons.person),
              title: const Text('Per me'),
              onTap: () => Navigator.pop(context, ''),
            ),
            for (final m in others)
              ListTile(
                leading: const Icon(Icons.group),
                title: Text(m.name),
                subtitle: const Text('Lo vedrà sul suo telefono'),
                onTap: () => Navigator.pop(context, m.person),
              ),
          ],
        ),
      ),
    );
  }

  /// Runs [action]; a refusal from the core becomes a message, never a crash.
  Future<T?> _guard<T>(FutureOr<T> Function() action) async {
    try {
      return await action();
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
    final parts = await _guard(() => _regia.splitNote(text));
    if (parts == null) return;
    if (parts.length > 1) return _captureMany(parts);
    final captured = await _guard(() => _regia.capture(text));
    if (captured == null) return;
    _input.clear();
    await _refresh();
    if (!mounted) return;
    if (captured.items != null && await _offerList(captured)) return;
    if (mounted) await _review(captured);
  }

  /// One sentence, several things: each part is stored as a note, then all are shown together.
  Future<void> _captureMany(List<Part> parts) async {
    final got = <Captured>[];
    for (final p in parts) {
      final c = await _guard(() => _regia.capture(p.text));
      if (c != null) got.add(c);
    }
    _input.clear();
    await _refresh();
    if (mounted && got.isNotEmpty) await _reviewMany(parts, got);
  }

  String _describe(Part p, Captured c) {
    final pr = c.proposal;
    if (c.items != null) return 'Spesa: ${c.items!.join(', ')}';
    if (pr.kind != 'at') return 'Resta come nota, senza promemoria';
    final who = p.name == null ? '' : ' per ${p.name}';
    return 'Promemoria ${when(pr.at!)}$who';
  }

  /// Every part with what the rules read in it. Nothing is reminded or listed until "Conferma".
  /// A part left unticked is discarded; one the rules could not date stays as a note.
  Future<void> _reviewMany(List<Part> parts, List<Captured> got) async {
    // `got` may be shorter than `parts` if a part was refused; match by note text.
    final byText = {for (final c in got) c.note.text: c};
    final shown = [
      for (final p in parts)
        if (byText[p.text.trim()] != null) (p, byText[p.text.trim()]!),
    ];
    final on = List<bool>.filled(shown.length, true);
    final choice = await showModalBottomSheet<bool>(
      context: context,
      isScrollControlled: true,
      builder: (context) => StatefulBuilder(
        builder: (context, set) => SafeArea(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Text(
                  'Ho letto ${shown.length} cose',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
                Flexible(
                  child: ListView(
                    shrinkWrap: true,
                    children: [
                      for (var i = 0; i < shown.length; i++)
                        CheckboxListTile(
                          value: on[i],
                          onChanged: (v) => set(() => on[i] = v ?? false),
                          title: Text(shown[i].$1.text),
                          subtitle: Text(_describe(shown[i].$1, shown[i].$2)),
                        ),
                    ],
                  ),
                ),
                Wrap(
                  alignment: WrapAlignment.end,
                  spacing: 8,
                  children: [
                    TextButton(
                      onPressed: () => Navigator.pop(context, false),
                      child: const Text('Solo note'),
                    ),
                    FilledButton(
                      onPressed: () => Navigator.pop(context, true),
                      child: const Text('Conferma'),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    );
    if (choice != true) return;
    for (var i = 0; i < shown.length; i++) {
      final (p, c) = shown[i];
      if (!on[i]) {
        await _guard(() => _regia.cancel(c.note.id));
      } else if (c.items != null) {
        await _guard(() => _regia.fileToList(c.note.id, c.items!));
      } else if (c.proposal.kind == 'at') {
        await _confirm(c.note.id, c.proposal.at!, person: p.person ?? '');
      }
    }
    await _changed();
  }

  /// "Is this a shopping list?" Items are only filed after the person confirms and may edit them first.
  /// Returns true when the note became list items.
  Future<bool> _offerList(Captured c) async {
    var edited = c.items!.join('\n');
    final text = await showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      builder: (context) => SafeArea(
        child: Padding(
          padding: EdgeInsets.fromLTRB(
            16,
            16,
            16,
            16 + MediaQuery.viewInsetsOf(context).bottom,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                'È una lista della spesa?',
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const Text('Un articolo per riga: puoi correggere.'),
              const SizedBox(height: 8),
              TextFormField(
                initialValue: edited,
                onChanged: (v) => edited = v,
                minLines: 2,
                maxLines: 8,
                decoration: const InputDecoration(border: OutlineInputBorder()),
              ),
              const SizedBox(height: 12),
              Wrap(
                alignment: WrapAlignment.end,
                spacing: 8,
                children: [
                  TextButton(
                    onPressed: () => Navigator.pop(context),
                    child: const Text('Solo nota'),
                  ),
                  FilledButton(
                    onPressed: () => Navigator.pop(context, edited),
                    child: const Text('Aggiungi alla spesa'),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
    if (text == null) return false;
    final items = text.split('\n');
    final added = await _guard(() => _regia.fileToList(c.note.id, items));
    if (added == null) return false;
    await _changed();
    _tabs.animateTo(1);
    _say(
      added.isEmpty
          ? 'Erano già in lista.'
          : 'Aggiunti alla spesa: ${added.length}.',
    );
    return true;
  }

  /// The list's own box: "latte, pane e uova" becomes items by the same rules as a note.
  Future<void> _addItems() async {
    final items = await _guard(() => _regia.splitItems(_input.text));
    if (items == null) return;
    if (items.isEmpty) {
      _say('Scrivi qualcosa prima.');
      return;
    }
    final added = await _guard(() => _regia.addItems(items));
    if (added == null) return;
    _input.clear();
    await _changed();
    if (added.isEmpty) _say('Erano già in lista.');
  }

  Future<void> _bought(Note n) async {
    await _guard(() => _regia.bought(n.id));
    await _changed();
  }

  Future<void> _accept(Suggestion s) async {
    await _guard(() => _regia.acceptSuggestion(s.key));
    await _changed();
  }

  Future<void> _skip(Suggestion s) async {
    await _guard(() => _regia.skipSuggestion(s.key));
    await _changed();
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
        await _changed();
    }
  }

  Future<void> _confirm(String id, DateTime due, {String? person}) async {
    final who = person ?? await _who();
    if (who == null) return;
    final note = await _guard(
      () => who.isEmpty ? _regia.confirm(id, due) : _regia.assign(id, who, due),
    );
    if (note != null && note.mine) {
      try {
        await widget.askExact?.call();
      } on Object {
        // Inexact alarms still deliver.
      }
    }
    await _refresh();
    if (note != null) {
      _say(
        note.mine
            ? 'Promemoria: ${when(note.due!)}'
            : 'Per ${note.assignedTo}: ${when(note.due!)}',
      );
    }
    await _syncFamily();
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
        await _changed();
      case 'discard':
        await _guard(() => _regia.cancel(n.id));
        await _changed();
    }
  }

  /// Pull down to sync with the family.
  Widget _pullable(Widget child) => _family == null
      ? child
      : RefreshIndicator(
          onRefresh: () => _syncFamily(say: true),
          child: child is ListView
              ? child
              : ListView(
                  children: [
                    Padding(padding: const EdgeInsets.all(48), child: child),
                  ],
                ),
        );

  Widget _spesa() {
    return ListView(
      children: [
        if (_items.isEmpty && _suggestions.isEmpty)
          const ListTile(title: Text('La lista della spesa è vuota.')),
        if (_suggestions.isNotEmpty)
          const ListTile(
            title: Text('Potrebbe servirti'),
            subtitle: Text('Proposte: decidi tu se aggiungerle.'),
          ),
        for (final s in _suggestions)
          Card(
            child: Column(
              children: [
                ListTile(
                  title: Text(s.text),
                  subtitle: Text(
                    'di solito ogni ${s.everyDays} giorni · ultimo acquisto ${day(s.last)} · ${s.trips} acquisti',
                  ),
                ),
                OverflowBar(
                  children: [
                    TextButton(
                      onPressed: () => _skip(s),
                      child: const Text('Non ora'),
                    ),
                    FilledButton.tonal(
                      onPressed: () => _accept(s),
                      child: const Text('Aggiungi'),
                    ),
                  ],
                ),
              ],
            ),
          ),
        if (_items.isNotEmpty && _suggestions.isNotEmpty)
          const ListTile(title: Text('Da comprare')),
        for (final n in _items)
          ListTile(
            leading: Checkbox(
              value: false,
              semanticLabel: 'Segna come comprato',
              onChanged: (_) => _bought(n),
            ),
            title: Text(n.text),
          ),
        if (widget.places != null) ...[
          const Divider(),
          PlacesSection(store: widget.places!, say: _say),
        ],
      ],
    );
  }

  Widget _notesList() => _notes.isEmpty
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
                  await _changed();
                },
              ),
              title: Text(n.text),
              subtitle: n.due == null
                  ? null
                  : Text(
                      [
                        when(n.due!),
                        if (!n.dueConfirmed) 'da confermare',
                        if (n.assignedTo != null)
                          n.mine ? 'per te' : 'per ${n.assignedTo}',
                      ].join(' · '),
                    ),
              trailing: n.dueConfirmed && n.mine
                  ? const Icon(
                      Icons.notifications_active,
                      semanticLabel: 'Promemoria attivo',
                    )
                  : null,
              onTap: () => _actions(n),
            );
          },
        );

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(
      title: const Text('Regìa'),
      bottom: TabBar(
        controller: _tabs,
        tabs: const [
          Tab(text: 'Note'),
          Tab(text: 'Spesa'),
          Tab(text: 'Famiglia'),
        ],
      ),
    ),
    body: TabBarView(
      controller: _tabs,
      children: [
        _pullable(_notesList()),
        _pullable(_spesa()),
        FamilyTab(
          regia: _regia,
          family: _family,
          guard: _guard,
          say: _say,
          onChanged: _familyChanged,
          onSync: () => _syncFamily(say: true),
        ),
      ],
    ),
    // In the bottom bar, so a message appears above the field instead of covering it; lifted above the keyboard.
    bottomNavigationBar: _tabs.index == 2
        ? null
        : Padding(
            padding: EdgeInsets.only(
              bottom: MediaQuery.viewInsetsOf(context).bottom,
            ),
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
                        decoration: InputDecoration(
                          hintText: _tabs.index == 0
                              ? 'Scrivi o detta col microfono della tastiera…'
                              : 'Aggiungi alla spesa: latte, pane e uova',
                          border: const OutlineInputBorder(),
                        ),
                      ),
                    ),
                    IconButton(
                      icon: const Icon(Icons.send),
                      tooltip: _tabs.index == 0
                          ? 'Salva nota'
                          : 'Aggiungi alla spesa',
                      onPressed: _tabs.index == 0 ? _capture : _addItems,
                    ),
                  ],
                ),
              ),
            ),
          ),
  );
}
