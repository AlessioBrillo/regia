// The backup page: a recovery code shown once and typed back, a sealed file saved where the person chooses, and
// the restore on a fresh phone. The core seals and opens; this file only moves the file and asks the person.
import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:path_provider/path_provider.dart';

import 'format.dart' show describe, when;
import 'regia.dart';

/// Where the sealed file goes and comes from. Tests pass fakes; the phone uses the system's file dialogs.
class BackupFiles {
  const BackupFiles({
    required this.save,
    required this.pick,
    required this.tempDir,
  });

  /// Lets the person choose where to put [bytes]; false when they cancelled.
  final Future<bool> Function(String name, Uint8List bytes) save;

  /// Lets the person choose a backup file; null when they cancelled.
  final Future<Uint8List?> Function() pick;

  /// A private folder for the file while it is made or read.
  final Future<String> Function() tempDir;
}

BackupFiles nativeBackupFiles() => BackupFiles(
  save: (name, bytes) async =>
      await FilePicker.saveFile(fileName: name, bytes: bytes) != null,
  pick: () async {
    final file = await FilePicker.pickFile();
    return file == null ? null : await file.readAsBytes();
  },
  tempDir: () async => (await getTemporaryDirectory()).path,
);

/// More than this many days without a backup, the app bar says so.
const backupMaxAgeDays = 14;

/// Whether to nudge: there is something to lose and no recent backup.
bool backupDue(BackupStatus s, DateTime now) =>
    !s.confirmed ||
    s.last == null ||
    now.difference(s.last!).inDays > backupMaxAgeDays;

/// The code in groups of five, to read and copy; the core ignores the spaces.
String groupedCode(String code) =>
    code.replaceAllMapped(RegExp('.{1,5}'), (m) => '${m[0]} ').trim();

class BackupPage extends StatefulWidget {
  const BackupPage({
    super.key,
    required this.regia,
    required this.files,
    required this.onChanged,
  });

  final Regia regia;
  final BackupFiles files;

  /// The store or the backup state changed: the home page reloads.
  final Future<void> Function() onChanged;

  @override
  State<BackupPage> createState() => _BackupPageState();
}

/// Asks for the recovery code; owns, and disposes, the field that holds it.
class _CodeDialog extends StatefulWidget {
  const _CodeDialog();

  @override
  State<_CodeDialog> createState() => _CodeDialogState();
}

class _CodeDialogState extends State<_CodeDialog> {
  final _field = TextEditingController();

  @override
  void dispose() {
    _field.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: const Text('Codice di recupero'),
    content: TextField(
      controller: _field,
      autofocus: true,
      minLines: 2,
      maxLines: 5,
      autocorrect: false,
      enableSuggestions: false,
      decoration: const InputDecoration(
        hintText: 'Incolla o scrivi il codice',
        border: OutlineInputBorder(),
      ),
    ),
    actions: [
      TextButton(
        onPressed: () => Navigator.pop(context),
        child: const Text('Annulla'),
      ),
      FilledButton(
        onPressed: () => Navigator.pop(context, _field.text),
        child: const Text('Ripristina'),
      ),
    ],
  );
}

class _BackupPageState extends State<BackupPage> {
  BackupStatus? _status;

  /// The code just made, kept only here: leaving the page forgets it.
  String? _code;
  final _typed = TextEditingController();
  bool _busy = false;

  Regia get _regia => widget.regia;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _typed.dispose();
    super.dispose();
  }

  void _say(String text) {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(text)));
  }

  /// One action at a time; a refusal from the core becomes a message.
  Future<bool> _run(Future<void> Function() action) async {
    if (_busy) return false;
    setState(() => _busy = true);
    try {
      await action();
      return true;
    } on RegiaError catch (e) {
      _say(_words(e));
      return false;
    } on Object {
      _say('Non sono riuscito a leggere o scrivere il file.');
      return false;
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  String _words(RegiaError e) => switch (e.kind) {
    'backup_not_set' => 'Crea prima il codice di recupero.',
    'backup_unconfirmed' => 'Conferma prima il codice di recupero.',
    'backup_code' =>
      'Il codice non è corretto: controlla di averlo copiato tutto.',
    'backup_file' =>
      'Questo file non è un backup che si apre con questo codice, oppure è danneggiato.',
    'backup_not_empty' =>
      'Questo telefono ha già delle note o una famiglia: ripristina su un\'installazione nuova.',
    _ => describe(e),
  };

  Future<void> _load() async {
    await _run(() async {
      final status = _regia.backupStatus();
      if (mounted) setState(() => _status = status);
    });
  }

  Future<void> _newCode() async {
    final replacing = _status?.confirmed ?? false;
    if (replacing) {
      final ok = await showDialog<bool>(
        context: context,
        builder: (context) => AlertDialog(
          title: const Text('Nuovo codice di recupero?'),
          content: const Text(
            'I backup già fatti si aprono solo con il codice vecchio. Da ora in poi vale quello nuovo.',
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context, false),
              child: const Text('Annulla'),
            ),
            FilledButton(
              onPressed: () => Navigator.pop(context, true),
              child: const Text('Crea'),
            ),
          ],
        ),
      );
      if (ok != true) return;
    }
    await _run(() async {
      final code = _regia.backupSetup();
      final status = _regia.backupStatus();
      if (!mounted) return;
      _typed.clear();
      setState(() {
        _code = code;
        _status = status;
      });
    });
  }

  Future<void> _confirm() async {
    final ok = await _run(() async {
      _regia.backupConfirm(_typed.text);
      final status = _regia.backupStatus();
      if (!mounted) return;
      setState(() {
        _code = null;
        _status = status;
      });
    });
    if (ok) {
      if (mounted) _typed.clear();
      _say('Codice confermato. Ora puoi salvare un backup.');
      await widget.onChanged();
    }
  }

  Future<void> _save() async {
    var saved = false;
    final ok = await _run(() async {
      final dir = await widget.files.tempDir();
      final now = DateTime.now();
      final name =
          'regia-${now.year}-${now.month.toString().padLeft(2, '0')}-${now.day.toString().padLeft(2, '0')}.backup';
      final temp = File('$dir/$name');
      try {
        _regia.backupTo(temp.path);
        saved = await widget.files.save(name, temp.readAsBytesSync());
      } finally {
        if (temp.existsSync()) temp.deleteSync();
      }
      if (saved) {
        _regia.backupSaved();
        final status = _regia.backupStatus();
        if (mounted) setState(() => _status = status);
      }
    });
    if (ok && saved) {
      _say('Backup salvato. Tieni al sicuro il file e il codice.');
      await widget.onChanged();
    }
  }

  Future<String?> _askCode() => showDialog<String>(
    context: context,
    builder: (context) => const _CodeDialog(),
  );

  Future<void> _restore() async {
    final bytes = await widget.files.pick();
    if (bytes == null || !mounted) return;
    final code = await _askCode();
    if (code == null || code.trim().isEmpty) return;
    final ok = await _run(() async {
      final dir = await widget.files.tempDir();
      final temp = File('$dir/restore.backup')..writeAsBytesSync(bytes);
      try {
        _regia.restore(temp.path, code);
      } finally {
        if (temp.existsSync()) temp.deleteSync();
      }
      final status = _regia.backupStatus();
      if (mounted) setState(() => _status = status);
    });
    if (ok) {
      _say(
        'Backup ripristinato. Se facevi parte di una famiglia, rientra con un nuovo invito.',
      );
      await widget.onChanged();
    }
  }

  List<Widget> _codeSection() => [
    Text(
      'Il tuo codice di recupero',
      style: Theme.of(context).textTheme.titleMedium,
    ),
    const SizedBox(height: 8),
    Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: SelectableText(
          groupedCode(_code!),
          style: const TextStyle(fontFamily: 'monospace'),
        ),
      ),
    ),
    const SizedBox(height: 8),
    const Text(
      'Lo vedi una sola volta. Scrivilo su carta o salvalo in un gestore di password. Senza questo codice il '
      'backup non si apre e nessuno, nemmeno io, può recuperarlo.',
    ),
    Align(
      alignment: Alignment.centerLeft,
      child: TextButton.icon(
        icon: const Icon(Icons.copy),
        label: const Text('Copia'),
        onPressed: () async {
          await Clipboard.setData(ClipboardData(text: groupedCode(_code!)));
          _say('Codice copiato.');
        },
      ),
    ),
    const SizedBox(height: 8),
    TextField(
      controller: _typed,
      minLines: 2,
      maxLines: 5,
      autocorrect: false,
      enableSuggestions: false,
      decoration: const InputDecoration(
        labelText: 'Riscrivi o incolla il codice per confermare',
        border: OutlineInputBorder(),
      ),
    ),
    const SizedBox(height: 8),
    FilledButton(
      onPressed: _busy ? null : _confirm,
      child: const Text('Conferma il codice'),
    ),
  ];

  List<Widget> _readySection(BackupStatus s) => [
    ListTile(
      contentPadding: EdgeInsets.zero,
      leading: Icon(
        s.last == null || backupDue(s, DateTime.now())
            ? Icons.warning_amber
            : Icons.check_circle_outline,
      ),
      title: const Text('Ultimo backup'),
      subtitle: Text(s.last == null ? 'Mai' : when(s.last!)),
    ),
    FilledButton.icon(
      icon: const Icon(Icons.save_alt),
      label: const Text('Salva un backup ora'),
      onPressed: _busy ? null : _save,
    ),
    TextButton(
      onPressed: _busy ? null : _newCode,
      child: const Text('Crea un nuovo codice di recupero'),
    ),
  ];

  @override
  Widget build(BuildContext context) {
    final s = _status;
    return Scaffold(
      appBar: AppBar(title: const Text('Backup')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text(
            'Il backup è un file cifrato con le tue note, la spesa e il registro. Si apre solo con il codice di '
            'recupero: nessun altro, nemmeno il server di famiglia, può leggerlo. Non contiene la famiglia '
            '(si rientra con un nuovo invito) né i negozi salvati.',
          ),
          const SizedBox(height: 16),
          if (s == null)
            const SizedBox.shrink()
          else if (_code != null)
            ..._codeSection()
          else if (s.confirmed)
            ..._readySection(s)
          else ...[
            if (s.setUp)
              const Padding(
                padding: EdgeInsets.only(bottom: 8),
                child: Text(
                  'Il codice precedente non è stato confermato: creane uno nuovo.',
                ),
              ),
            FilledButton(
              onPressed: _busy ? null : _newCode,
              child: const Text('Crea il codice di recupero'),
            ),
          ],
          const Divider(height: 40),
          Text('Ripristina', style: Theme.of(context).textTheme.titleMedium),
          const SizedBox(height: 8),
          const Text(
            'Su un telefono nuovo: installa Regìa, poi scegli il file di backup e inserisci il codice. '
            'Funziona solo se qui non ci sono ancora note né una famiglia.',
          ),
          const SizedBox(height: 8),
          OutlinedButton.icon(
            icon: const Icon(Icons.restore),
            label: const Text('Ripristina da un file'),
            onPressed: _busy ? null : _restore,
          ),
        ],
      ),
    );
  }
}
