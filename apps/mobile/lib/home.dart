// The home page: the Oggi, Agenda, Spesa and Famiglia tabs, capture and review, and the sync that keeps them current.
import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'agenda.dart';
import 'ask.dart';
import 'backup.dart';
import 'done.dart';
import 'family.dart';
import 'format.dart';
import 'places.dart';
import 'plan.dart';
import 'regia.dart';
import 'reminders.dart';
import 'share.dart';

/// What an empty home page offers to try: one sentence, a reminder and a shopping list.
const example = "Domani alle 9 chiamare l'idraulico, compra latte e pane";

class HomePage extends StatefulWidget {
  const HomePage({
    super.key,
    required this.regia,
    required this.sync,
    this.askExact,
    this.exactAllowed,
    this.allowExact,
    this.places,
    this.backupFiles,
    this.share,
    this.planSync,
  });

  final Regia regia;
  final Future<void> Function()? askExact;
  final Future<bool> Function()? exactAllowed;
  final Future<void> Function()? allowExact;
  final Future<void> Function(List<Note>, [Nudge?]) sync;
  final PlaceStore? places;
  final BackupFiles? backupFiles;
  final ShareBridge? share;
  final Future<void> Function(bool inFamily)? planSync;

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage>
    with SingleTickerProviderStateMixin {
  final _input = TextEditingController();
  late final _tabs = TabController(length: 4, vsync: this)
    ..addListener(() => setState(() {}));
  List<Note> _notes = [];
  List<Note> _items = [];
  List<Suggestion> _suggestions = [];
  Family? _family;
  bool _backupDue = false;
  bool _syncing = false;

  /// This phone has reminders and Android may deliver them late.
  bool _late = false;
  bool? _planned;
  late final AppLifecycleListener _lifecycle;

  Regia get _regia => widget.regia;

  @override
  void initState() {
    super.initState();
    _lifecycle = AppLifecycleListener(
      // A notification button may have closed a note meanwhile.
      onResume: () => _refresh().then((_) => _syncFamily()),
    );
    _refresh().then((_) => _syncFamily());
    widget.share?.listen(_takeShared);
    _takeShared();
  }

  /// A text shared from another app goes into the capture field, never further by itself.
  Future<void> _takeShared() async {
    // A picture takes a few seconds, a text none.
    final slow = Timer(
      const Duration(milliseconds: 400),
      () => _say('Leggo la foto, qui sul telefono…'),
    );
    try {
      final got = await widget.share?.take();
      slow.cancel();
      if (got == null) return;
      if (got.text != null) return _fill(got.text!);
      await _fillFromPicture(got.lines);
    } on PlatformException {
      _say('Non ho potuto leggere quello che è arrivato.');
    } finally {
      slow.cancel();
    }
  }

  /// The title and the date of a photographed sheet go into the field; the whole text is one tap away.
  Future<void> _fillFromPicture(List<Line> lines) async {
    if (!mounted) return;
    ScaffoldMessenger.of(context).clearSnackBars();
    if (lines.isEmpty) {
      return _say(
        'Non ho letto parole: riprova con più luce e il foglio dritto.',
      );
    }
    final all = lines.map((l) => l.text).join('\n');
    final gist = await _guard(() => _regia.gist(lines));
    if (!mounted) return;
    final before = _input.text;
    _fill(gist ?? all);
    if (gist == null) return;
    ScaffoldMessenger.of(context)
      ..clearSnackBars()
      ..showSnackBar(
        SnackBar(
          content: const Text(
            'Ho preso il titolo e la data. Controlla e invia.',
          ),
          persist: false,
          duration: const Duration(seconds: 10),
          action: SnackBarAction(
            label: 'Tutto il testo',
            onPressed: () {
              _input.text = before;
              _fill(all);
            },
          ),
        ),
      );
  }

  Future<void> _photo() async {
    final camera = await showModalBottomSheet<bool>(
      context: context,
      builder: (context) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const ListTile(
              title: Text('Leggi un foglio'),
              subtitle: Text(
                'Il testo è letto qui sul telefono: la foto non va da nessuna parte.',
              ),
            ),
            ListTile(
              leading: const Icon(Icons.photo_camera_outlined),
              title: const Text('Scatta una foto'),
              onTap: () => Navigator.pop(context, true),
            ),
            ListTile(
              leading: const Icon(Icons.photo_library_outlined),
              title: const Text('Scegli una foto'),
              onTap: () => Navigator.pop(context, false),
            ),
          ],
        ),
      ),
    );
    if (camera == null) return;
    try {
      await (camera ? widget.share!.camera() : widget.share!.choose());
    } on PlatformException {
      _say('Non trovo un\'app per farlo.');
    }
  }

  Future<void> _paste() async {
    final data = await Clipboard.getData(Clipboard.kTextPlain);
    _fill(data?.text ?? '');
  }

  /// Adds [raw] to what is already written, so that nothing typed is lost.
  void _fill(String raw) {
    if (!mounted) return;
    final (:text, :cut) = cleanShared(raw);
    if (text.isEmpty) return _say('Nessun testo da incollare.');
    final before = _input.text.trimRight();
    final all = before.isEmpty ? text : '$before\n$text';
    _input.value = TextEditingValue(
      text: all,
      selection: TextSelection.collapsed(offset: all.length),
    );
    _tabs.animateTo(0);
    _say(
      cut
          ? 'Testo lungo: ho tenuto i primi $maxShared caratteri. Controlla e invia.'
          : 'Controlla il testo e invia.',
    );
  }

  Future<void> _send(Note n) async {
    try {
      await widget.share!.send(messageFor(n));
    } on PlatformException {
      _say('Non ho potuto aprire la condivisione.');
    }
  }

  @override
  void dispose() {
    widget.share?.listen(null);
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
      // Only when there is something to lose, and only where the phone can save a file.
      final due =
          widget.backupFiles != null &&
          (notes.isNotEmpty || items.isNotEmpty) &&
          backupDue(_regia.backupStatus(), DateTime.now());
      setState(() {
        _backupDue = due;
        _family = family;
        _notes = notes;
        _items = items;
        _suggestions = suggestions;
      });
      return true;
    });
    if (ok != true) return;
    await _checkExact();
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

  /// Also for who only receives reminders from others and was never asked for the permission.
  Future<void> _checkExact() async {
    var late = false;
    if (_notes.any((n) => n.dueConfirmed && n.mine)) {
      try {
        late = !(await widget.exactAllowed?.call() ?? true);
      } on Object {
        // Unknown: no warning is better than a wrong one.
      }
    }
    if (mounted && late != _late) setState(() => _late = late);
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
        if (report.outdated)
          'Aggiorna Regìa: in famiglia c\'è una versione più nuova. Fino ad allora le novità restano in attesa, '
              'senza perdersi.',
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

  /// Closes [n] with [close], shows it and offers to undo it, then tells the family.
  Future<void> _close(Note n, String said, Note Function(String) close) async {
    final closed = await _guard(() => close(n.id));
    await _refresh();
    if (closed != null && mounted) {
      // A note that repeats is open again for its next time.
      final next = _notes.where((o) => o.id == n.id).firstOrNull?.due;
      ScaffoldMessenger.of(context)
        // Older messages would keep the undo waiting behind them.
        ..clearSnackBars()
        ..showSnackBar(
          SnackBar(
            content: Text(
              [
                '$said: ${n.text}',
                if (next != null) 'Prossima volta: ${when(next)}',
              ].join('\n'),
            ),
            // A message with a button stays until tapped unless told otherwise.
            persist: false,
            duration: const Duration(seconds: 6),
            action: SnackBarAction(
              label: 'Annulla',
              onPressed: () => _reopen(n),
            ),
          ),
        );
    }
    await _syncFamily();
  }

  Future<bool> _reopen(Note n) async {
    final back = await _guard(() => _regia.reopen(n));
    await _changed();
    return back != null;
  }

  Future<void> _showDone({bool bin = false}) async {
    final done = await _guard(bin ? _regia.bin : _regia.done);
    if (done == null || !mounted) return;
    await Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (context) => DonePage(notes: done, reopen: _reopen, bin: bin),
      ),
    );
  }

  /// The steps offered by hand; "ogni 2 settimane" is read from the words of a note.
  Future<void> _repeat(Note n) async {
    final from = n.due!.toLocal();
    final choices = [
      null,
      for (final unit in const ['day', 'week', 'month', 'year'])
        Repeat(1, unit, from),
    ];
    final choice = await showModalBottomSheet<int>(
      context: context,
      builder: (context) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            for (final (i, r) in choices.indexed)
              ListTile(
                title: Text(r?.label ?? 'mai'),
                onTap: () => Navigator.pop(context, i),
              ),
          ],
        ),
      ),
    );
    if (choice == null) return;
    await _guard(() => _regia.repeat(n.id, choices[choice]));
    await _changed();
  }

  Future<void> _edit(Note n) async {
    var edited = n.text;
    final text = await showDialog<String>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Correggi il testo'),
        content: TextFormField(
          initialValue: edited,
          onChanged: (v) => edited = v,
          autofocus: true,
          minLines: 1,
          maxLines: 6,
          textCapitalization: TextCapitalization.sentences,
          decoration: const InputDecoration(border: OutlineInputBorder()),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('Annulla'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, edited),
            child: const Text('Salva'),
          ),
        ],
      ),
    );
    if (text == null || text.trim() == n.text) return;
    await _guard(() => _regia.edit(n.id, text));
    await _changed();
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
    if (mounted) await _review(captured, parts.firstOrNull);
  }

  /// One sentence, several things: each part is stored as a note, then all are shown together.
  Future<void> _captureMany(List<Part> parts) async {
    final got = <Captured>[];
    final unsaved = <String>[];
    for (final p in parts) {
      final c = await _guard(() => _regia.capture(p.text));
      if (c != null) {
        got.add(c);
      } else {
        unsaved.add(p.text);
      }
    }
    // Only what was saved leaves the field: the rest is not typed twice, nor lost.
    _input.text = unsaved.join('\n');
    await _refresh();
    if (mounted && got.isNotEmpty) await _reviewMany(parts, got);
  }

  /// [list]: the part goes to the shopping list, which keeps no date; what is left out is said.
  String _describe(
    Captured c,
    DateTime? due,
    String? chosen,
    String person,
    bool list,
  ) {
    if (list) {
      final items = 'Spesa: ${c.items!.join(', ')}';
      return c.proposal.dated ? '$items, senza la data' : items;
    }
    final who = _forWhom(person);
    if (due == null) {
      return c.proposal.repeats || c.proposal.unit != null
          ? 'Si ripete: tocca per scegliere la prima volta$who'
          : 'Tocca per scegliere quando$who, o resta una nota';
    }
    final repeat = c.proposal.repeatFrom(due);
    final how = repeat == null ? '' : '${repeat.label}, dal ';
    return 'Promemoria $how${when(due)}${chosen == null ? '' : ' ($chosen)'}$who';
  }

  String _describePlan(Draft d, Captured c) {
    final repeat = c.proposal.repeatFrom(d.starts!);
    final chosen = c.proposal.chosen;
    return [
      'Impegno ${repeat == null ? '' : '${repeat.label}, dal '}${day(d.starts!)}, ${span(d.starts!, d.ends)}'
          '${chosen == null ? '' : ' ($chosen)'}'
          '${d.who == everyone
              ? ' per tutti'
              : d.who == null
              ? ''
              : _forWhom(d.who!)}',
      noticesLabel(d.notices, d.starts!),
    ].join('\n');
  }

  /// " per Marco", or nothing for this phone's person.
  String _forWhom(String person) {
    for (final m in _family?.others ?? const <Member>[]) {
      if (m.person == person) return ' per ${m.name}';
    }
    return '';
  }

  /// Every part with what the rules read in it. Nothing is reminded or listed until "Conferma".
  /// Tapping a part changes its time and person. A part left unticked is discarded; one without a date stays a note.
  Future<void> _reviewMany(List<Part> parts, List<Captured> got) async {
    // `got` may be shorter than `parts` if a part was refused; match by note text.
    final byText = {for (final c in got) c.note.text: c};
    final shown = [
      for (final p in parts)
        if (byText[p.text.trim()] != null) (p, byText[p.text.trim()]!),
    ];
    final on = List<bool>.filled(shown.length, true);
    final due = [for (final (_, c) in shown) c.proposal.moment(_regia.now)];
    final chosen = [for (final (_, c) in shown) c.proposal.chosen];
    final person = [for (final (p, _) in shown) p.person ?? ''];
    final plans = [
      for (final (p, c) in shown)
        c.appointment == null || c.proposal.moment(_regia.now) == null
            ? null
            : _draft(c, p.person),
    ];
    // Something to buy by a day is proposed as a reminder: the list would drop the day.
    final list = [
      for (var i = 0; i < shown.length; i++)
        shown[i].$2.items != null && due[i] == null,
    ];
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
                        ListTile(
                          leading: Checkbox(
                            value: on[i],
                            semanticLabel: 'Tieni: ${shown[i].$1.text}',
                            onChanged: (v) => set(() => on[i] = v ?? false),
                          ),
                          title: Text(shown[i].$1.text),
                          subtitle: Text(
                            plans[i] != null && !list[i]
                                ? _describePlan(plans[i]!, shown[i].$2)
                                : _describe(
                                    shown[i].$2,
                                    due[i],
                                    chosen[i],
                                    person[i],
                                    list[i],
                                  ),
                          ),
                          trailing: shown[i].$2.items == null
                              ? const Icon(
                                  Icons.edit_outlined,
                                  semanticLabel: 'Cambia quando e per chi',
                                )
                              : shown[i].$2.proposal.dated
                              ? TextButton(
                                  onPressed: () =>
                                      set(() => list[i] = !list[i]),
                                  child: Text(
                                    list[i] ? 'Promemoria' : 'Alla spesa',
                                  ),
                                )
                              : null,
                          onTap: list[i]
                              ? null
                              : plans[i] != null
                              ? () async {
                                  final choice = await _showPlan(
                                    shown[i].$1.text,
                                    plans[i]!,
                                  );
                                  if (!context.mounted) return;
                                  set(() {
                                    switch (choice) {
                                      case PlanChoice.reminder:
                                        plans[i] = null;
                                      case PlanChoice.note:
                                        plans[i] = null;
                                        due[i] = null;
                                      case PlanChoice.discard:
                                        on[i] = false;
                                      case PlanChoice.confirmed || null:
                                    }
                                  });
                                }
                              : () async {
                                  final at = await _pickDateTime(
                                    due[i] ?? shown[i].$2.proposal.hint,
                                  );
                                  if (at == null || !mounted) return;
                                  final who = await _who();
                                  if (!context.mounted) return;
                                  set(() {
                                    due[i] = at;
                                    chosen[i] = null;
                                    person[i] = who ?? person[i];
                                  });
                                },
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
    final stored = <Note>[];
    for (var i = 0; i < shown.length; i++) {
      final c = shown[i].$2;
      if (!on[i]) {
        await _guard(() => _regia.cancel(c.note.id));
      } else if (list[i]) {
        await _guard(() => _regia.fileToList(c.note.id, c.items!));
      } else if (plans[i] != null) {
        final plan = plans[i]!;
        final repeat = c.proposal.repeatFrom(plan.starts!);
        final n = await _plan(c.note.id, plan, repeat: repeat, ask: false);
        if (n != null) stored.add(n);
      } else if (due[i] != null) {
        final n = await _confirm(
          c.note.id,
          due[i]!,
          person: person[i],
          repeat: c.proposal.repeatFrom(due[i]!),
          ask: false,
        );
        if (n != null) stored.add(n);
      }
    }
    await _changed();
    await _warnLate(stored);
    await _askExact();
  }

  /// "Is this a shopping list?" Items are only filed after the person confirms and may edit them first.
  /// With a date in the note the reminder comes first, because the list would drop the date.
  /// Returns true when the note became list items.
  Future<bool> _offerList(Captured c) async {
    var edited = c.items!.join('\n');
    final dated = c.proposal.dated;
    final evidence = c.proposal.evidence;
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
                dated
                    ? 'Promemoria o lista della spesa?'
                    : 'È una lista della spesa?',
                style: Theme.of(context).textTheme.titleMedium,
              ),
              if (dated)
                Text(
                  '${evidence == null ? 'C\'è una data' : 'Ho letto: «$evidence»'}. '
                  'Nella spesa la data non resta.',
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
                children: dated
                    ? [
                        OutlinedButton(
                          onPressed: () => Navigator.pop(context, edited),
                          child: const Text('Aggiungi alla spesa'),
                        ),
                        FilledButton(
                          onPressed: () => Navigator.pop(context),
                          child: const Text('Promemoria'),
                        ),
                      ]
                    : [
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
    _tabs.animateTo(2);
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

  Future<void> _bought(Note n) => _close(n, 'Comprato', _regia.bought);

  Future<void> _accept(Suggestion s) async {
    await _guard(() => _regia.acceptSuggestion(s.key));
    await _changed();
  }

  Future<void> _skip(Suggestion s) async {
    await _guard(() => _regia.skipSuggestion(s.key));
    await _changed();
  }

  /// Shows what the rules read and lets the person decide. Nothing is reminded without a confirmation here.
  /// [part] carries the member the note names, if any: they are proposed, and "Cambia" chooses someone else.
  Future<void> _review(Captured c, [Part? part]) async {
    final p = c.proposal;
    final at = p.moment(_regia.now);
    final read = ['Ho letto: «${p.evidence}»', ?p.chosen].join(', ');
    if (c.appointment != null) {
      final draft = _draft(c, part?.person);
      final said = p.evidence == null ? null : read;
      switch (await _showPlan(c.note.text, draft, read: said)) {
        case PlanChoice.confirmed:
          await _plan(c.note.id, draft, repeat: p.repeatFrom(draft.starts!));
          return;
        case PlanChoice.discard:
          return _close(c.note, 'Eliminata', _regia.cancel);
        case PlanChoice.note || null:
          return;
        case PlanChoice.reminder:
      }
      if (!mounted) return;
    }
    final repeat = at == null ? null : p.repeatFrom(at);
    final (String title, String detail) = switch (p.kind) {
      _ when repeat != null => (
        '${part?.name == null ? 'Ti ricordo' : 'Ricordo a ${part!.name}'} ${repeat.label}, dal ${when(at!)}?',
        read,
      ),
      _ when p.unit != null => ('Si ripete', '$read. Scegli la prima volta.'),
      _ when at != null => (
        part?.name == null
            ? 'Ti ricordo ${when(at)}?'
            : 'Ricordo a ${part!.name} ${when(at)}?',
        read,
      ),
      'day' => ('${day(p.day!)}: a che ora?', read),
      'ask' when p.day != null => (
        '${day(p.day!)}: a che ora?',
        'Il messaggio si può leggere in più modi.',
      ),
      'ask' when p.repeats => (
        'Si ripete',
        'Scegli la prima volta, poi tocca la nota per dire ogni quanto.',
      ),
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
                  if (p.dated && c.appointment == null)
                    TextButton(
                      onPressed: () => Navigator.pop(context, 'plan'),
                      child: const Text('È un impegno'),
                    ),
                  if (at != null)
                    OutlinedButton(
                      onPressed: () => Navigator.pop(context, 'pick'),
                      child: const Text('Cambia'),
                    ),
                  FilledButton(
                    onPressed: () =>
                        Navigator.pop(context, at != null ? 'confirm' : 'pick'),
                    child: Text(at != null ? 'Conferma' : 'Scegli quando'),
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
        await _confirm(c.note.id, at!, person: part?.person, repeat: repeat);
      case 'plan':
        final draft = _draft(c, part?.person);
        final done = await _showPlan(c.note.text, draft, fresh: false);
        if (done == PlanChoice.confirmed) {
          await _plan(c.note.id, draft, repeat: p.repeatFrom(draft.starts!));
        }
      case 'pick':
        final due = await _pickDateTime(at ?? p.hint);
        // With a proposal on screen, "Cambia" also means someone else may do it.
        final person = at == null ? part?.person : null;
        if (due != null) {
          await _confirm(
            c.note.id,
            due,
            person: person,
            repeat: p.repeatFrom(due),
          );
        }
      case 'discard':
        await _close(c.note, 'Eliminata', _regia.cancel);
    }
  }

  /// The appointment the rules read in [c], for [person] when the note names one.
  Draft _draft(Captured c, String? person) {
    final starts = c.proposal.moment(_regia.now);
    final shared = _family?.others.isNotEmpty ?? false;
    return Draft(
      starts: starts,
      ends: starts == null ? null : c.appointment?.ends,
      // Nothing is shared unless the words say so.
      who:
          person ??
          (shared && (c.appointment?.everyone ?? false) ? everyone : null),
      now: _regia.now,
    );
  }

  Future<PlanChoice?> _showPlan(
    String text,
    Draft draft, {
    String? read,
    String? except,
    bool fresh = true,
  }) => showPlan(
    context,
    text: text,
    draft: draft,
    read: read,
    except: except,
    fresh: fresh,
    now: _regia.now,
    members: _family?.members ?? const [],
    notes: _notes,
    pick: _pickDateTime,
  );

  /// Stores what the person confirmed on the sheet, then tells the family.
  Future<Note?> _plan(
    String id,
    Draft d, {
    Repeat? repeat,
    bool ask = true,
  }) async {
    final note = await _guard(
      () => _regia.plan(
        id,
        d.starts!,
        ends: d.ends,
        who: d.who,
        notices: d.notices,
      ),
    );
    if (note != null && repeat != null) {
      await _guard(() => _regia.repeat(note.id, repeat));
    }
    if (!ask) return note;
    if (note != null && mounted) {
      ScaffoldMessenger.of(context).clearSnackBars();
      _say('In agenda: ${when(d.starts!)}');
    }
    await _changed();
    if (note != null) {
      await _warnLate([note]);
      await _askExact();
    }
    return note;
  }

  Future<Note?> _confirm(
    String id,
    DateTime due, {
    String? person,
    Repeat? repeat,
    bool ask = true,
  }) async {
    var who = person ?? await _who();
    if (who == null) return null;
    if (who.isEmpty && _notes.any((n) => n.id == id && !n.mine)) {
      // Given to this phone's person instead of left without one: only a shared change reaches who had it before.
      who = _family?.members.where((m) => m.me).firstOrNull?.person ?? '';
    }
    final to = who;
    final note = await _guard(
      () => to.isEmpty ? _regia.confirm(id, due) : _regia.assign(id, to, due),
    );
    if (note != null && repeat != null) {
      await _guard(() => _regia.repeat(id, repeat));
    }
    await _refresh();
    if (note != null && mounted) {
      ScaffoldMessenger.of(context).clearSnackBars();
      _say(
        note.mine
            ? 'Promemoria: ${when(note.due!)}'
            : 'Per ${note.assignedTo}: ${when(note.due!)}',
      );
    }
    await _syncFamily();
    if (note != null && ask) {
      await _warnLate([note]);
      await _askExact();
    }
    return note;
  }

  /// The other phones look for news every 15 minutes at best: what is given to someone and due within the hour may
  /// reach them after its time.
  Future<void> _warnLate(List<Note> stored) async {
    final soon = _regia.now.add(const Duration(hours: 1));
    final others = _family?.others ?? const <Member>[];
    for (final n in stored) {
      final theirs = !n.mine || (n.appointment?.family ?? false);
      if (others.isEmpty || !theirs || n.due == null || n.due!.isAfter(soon)) {
        continue;
      }
      if (!mounted) return;
      final who = n.mine ? 'La famiglia' : n.assignedTo ?? 'Chi lo riceve';
      final send = await showDialog<bool>(
        context: context,
        builder: (context) => AlertDialog(
          title: const Text('Potrebbe arrivare tardi'),
          content: Text(
            '$who potrebbe non riceverlo in tempo: «${n.text}», ${when(n.due!)}.',
          ),
          actions: [
            if (widget.share != null)
              TextButton(
                onPressed: () => Navigator.pop(context, true),
                child: const Text('Invia il testo (esce da Regìa)'),
              ),
            FilledButton(
              onPressed: () => Navigator.pop(context, false),
              child: const Text('Va bene'),
            ),
          ],
        ),
      );
      if (send == true) await _send(n);
    }
  }

  /// Asks for exact alarms once this phone has a reminder of its own. It may open the system settings, and the person
  /// may not come back: everything must be saved and planned before. On return the reminders are planned again.
  Future<void> _askExact() async {
    if (!_notes.any((n) => n.dueConfirmed && n.mine)) return;
    try {
      await widget.askExact?.call();
    } on Object {
      // Inexact alarms still deliver.
    }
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
    final said = await _guard(() => _regia.original(n.id));
    if (!mounted) return;
    final choice = await showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      builder: (context) => SafeArea(
        child: ListView(
          shrinkWrap: true,
          children: [
            if (said != null)
              ListTile(title: Text('Avevi scritto: «$said»'), dense: true),
            if (n.appointment != null)
              ListTile(
                leading: const Icon(Icons.event),
                title: const Text('Modifica impegno'),
                subtitle: const Text('Quando, di chi è e quando ti avviso'),
                onTap: () => Navigator.pop(context, 'plan'),
              )
            else
              ListTile(
                leading: const Icon(Icons.alarm),
                title: Text(
                  n.repeat != null
                      ? 'Sposta solo questa volta'
                      : n.dueConfirmed
                      ? 'Cambia promemoria'
                      : 'Imposta promemoria',
                ),
                onTap: () => Navigator.pop(context, 'pick'),
              ),
            if (n.dueConfirmed && n.mine && n.appointment == null)
              ListTile(
                leading: const Icon(Icons.notifications_none),
                title: Text(noticesLabel(n.notices, n.due!)),
                onTap: () => Navigator.pop(context, 'notices'),
              ),
            if (n.dueConfirmed)
              ListTile(
                leading: const Icon(Icons.repeat),
                title: const Text('Ripeti'),
                subtitle: Text(n.repeat?.label ?? 'mai'),
                onTap: () => Navigator.pop(context, 'repeat'),
              ),
            ListTile(
              leading: const Icon(Icons.edit_outlined),
              title: const Text('Correggi il testo'),
              onTap: () => Navigator.pop(context, 'edit'),
            ),
            if (widget.share != null)
              ListTile(
                leading: const Icon(Icons.share_outlined),
                title: const Text('Invia a…'),
                subtitle: const Text(
                  'Con un\'altra app: il testo esce dalla cifratura di Regìa. La nota resta qui.',
                ),
                onTap: () => Navigator.pop(context, 'send'),
              ),
            if (n.appointment == null)
              ListTile(
                leading: const Icon(Icons.check),
                title: const Text('Fatto'),
                onTap: () => Navigator.pop(context, 'done'),
              ),
            ListTile(
              leading: const Icon(Icons.delete_outline),
              title: Text(
                n.repeat == null ? 'Elimina' : 'Elimina, anche le altre volte',
              ),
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
      case 'plan':
        final me = _family?.members.where((m) => m.me).firstOrNull;
        final draft = Draft(
          starts: n.due!.toLocal(),
          ends: n.appointment!.ends?.toLocal(),
          who: switch (whose(n)) {
            null => everyone,
            '' => n.assignedTo == null ? null : me?.person,
            final name =>
              _family?.others.where((m) => m.name == name).firstOrNull?.person,
          },
          notices: n.notices,
        );
        final done = await _showPlan(n.text, draft, except: n.id, fresh: false);
        if (done == PlanChoice.confirmed) await _plan(n.id, draft);
      case 'notices':
        if (!mounted) return;
        final chosen = await chooseNotices(context, n.notices, n.due!);
        if (chosen == null) return;
        await _guard(() => _regia.setNotices(n.id, chosen));
        await _changed();
      case 'repeat':
        await _repeat(n);
      case 'edit':
        await _edit(n);
      case 'send':
        await _send(n);
      case 'done':
        await _close(n, 'Fatto', _regia.complete);
      case 'discard':
        await _close(n, 'Eliminata', _regia.cancel);
    }
  }

  /// Pull down to sync with the family.
  Widget _pullable(Widget child) => _family == null
      ? child
      : RefreshIndicator(onRefresh: () => _syncFamily(say: true), child: child);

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

  Widget _notesList() {
    final now = _regia.now;
    return ListView(
      children: [
        if (_late)
          ListTile(
            leading: const Icon(Icons.alarm_off),
            title: const Text('I promemoria possono arrivare in ritardo'),
            subtitle: const Text(
              'Tocca e consenti «Sveglie e promemoria» a Regìa.',
            ),
            // On return the home page is refreshed and the warning goes.
            onTap: widget.allowExact,
          ),
        if (_notes.isEmpty) ..._empty(),
        for (final MapEntry(key: title, value: notes) in agenda(
          _notes,
          now,
        ).entries) ...[
          _header(title),
          for (final n in notes) _noteTile(n, late: title == 'In ritardo'),
        ],
        const Divider(),
        ListTile(
          leading: const Icon(Icons.history),
          title: const Text('Cose fatte'),
          onTap: _showDone,
        ),
        ListTile(
          leading: const Icon(Icons.delete_outline),
          title: const Text('Cestino'),
          onTap: () => _showDone(bin: true),
        ),
      ],
    );
  }

  List<Widget> _empty() => [
    const Padding(
      padding: EdgeInsets.fromLTRB(16, 32, 16, 8),
      child: Text('Niente da ricordare.', textAlign: TextAlign.center),
    ),
    // One tap writes the sentence; sending it is up to the person.
    ListTile(
      leading: const Icon(Icons.lightbulb_outline),
      title: const Text('Prova con una frase'),
      subtitle: const Text('«$example»'),
      onTap: () => _input.text = example,
    ),
  ];

  Widget _header(String title) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 16, 16, 4),
    child: Semantics(
      header: true,
      child: Text(
        title,
        style: Theme.of(context).textTheme.titleSmall?.copyWith(
          color: title == 'In ritardo'
              ? Theme.of(context).colorScheme.error
              : Theme.of(context).colorScheme.primary,
        ),
      ),
    ),
  );

  String _describeTurn(Note n) {
    final at = currentOf(n, _regia.now)!;
    final end = n.appointment!.ends == null ? null : at.add(lengthOf(n));
    return [
      '${day(at)}, ${span(at, end)}',
      if (n.repeat != null) n.repeat!.label,
      ?people(n),
    ].join(' · ');
  }

  Widget _noteTile(Note n, {required bool late}) => ListTile(
    leading: n.appointment != null
        ? const Padding(
            padding: EdgeInsets.all(12),
            child: Icon(Icons.event, semanticLabel: 'Impegno'),
          )
        : Checkbox(
            value: false,
            semanticLabel: 'Segna come fatto',
            onChanged: (_) => _close(n, 'Fatto', _regia.complete),
          ),
    title: Text(n.text),
    subtitle: n.appointment != null
        ? Text(_describeTurn(n))
        : n.due == null
        ? null
        : Text(
            [
              when(n.due!),
              if (n.repeat != null) n.repeat!.label,
              if (!n.dueConfirmed) 'da confermare',
              if (n.assignedTo != null)
                n.mine ? 'per te' : 'per ${n.assignedTo}',
            ].join(' · '),
          ),
    trailing: n.dueConfirmed && n.mine && !late
        ? const Icon(
            Icons.notifications_active,
            semanticLabel: 'Promemoria attivo',
          )
        : null,
    onTap: () => _actions(n),
  );

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(
      title: const Text('Regìa'),
      actions: [
        IconButton(
          tooltip: 'Chiedi o cerca',
          icon: const Icon(Icons.search),
          onPressed: () => Navigator.of(context).push(
            MaterialPageRoute<void>(
              builder: (context) => AskPage(
                ask: (text) => _guard(() => _regia.ask(text)),
                onTap: _actions,
              ),
            ),
          ),
        ),
        if (widget.backupFiles != null)
          IconButton(
            tooltip: _backupDue ? 'Backup: da fare' : 'Backup',
            icon: Badge(
              isLabelVisible: _backupDue,
              child: const Icon(Icons.cloud_upload_outlined),
            ),
            onPressed: () => Navigator.of(context).push(
              MaterialPageRoute<void>(
                builder: (context) => BackupPage(
                  regia: _regia,
                  files: widget.backupFiles!,
                  onChanged: _refresh,
                ),
              ),
            ),
          ),
      ],
      bottom: TabBar(
        controller: _tabs,
        tabs: const [
          Tab(text: 'Oggi'),
          Tab(text: 'Agenda'),
          Tab(text: 'Spesa'),
          Tab(text: 'Famiglia'),
        ],
      ),
    ),
    body: TabBarView(
      controller: _tabs,
      children: [
        _pullable(_notesList()),
        AgendaTab(
          notes: _notes,
          members: _family?.others ?? const [],
          now: _regia.now,
          onTap: _actions,
        ),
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
    bottomNavigationBar: _tabs.index == 3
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
                          hintText: _tabs.index != 2
                              ? 'Scrivi o detta col microfono della tastiera…'
                              : 'Aggiungi alla spesa: latte, pane e uova',
                          border: const OutlineInputBorder(),
                          suffixIcon: _tabs.index != 2
                              ? Row(
                                  mainAxisSize: MainAxisSize.min,
                                  children: [
                                    if (widget.share != null)
                                      IconButton(
                                        icon: const Icon(
                                          Icons.photo_camera_outlined,
                                        ),
                                        tooltip: 'Leggi un foglio',
                                        onPressed: _photo,
                                      ),
                                    IconButton(
                                      icon: const Icon(Icons.content_paste),
                                      tooltip: 'Incolla un messaggio',
                                      onPressed: _paste,
                                    ),
                                  ],
                                )
                              : null,
                        ),
                      ),
                    ),
                    IconButton(
                      icon: const Icon(Icons.send),
                      tooltip: _tabs.index != 2
                          ? 'Salva nota'
                          : 'Aggiungi alla spesa',
                      onPressed: _tabs.index != 2 ? _capture : _addItems,
                    ),
                  ],
                ),
              ),
            ),
          ),
  );
}
