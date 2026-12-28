// The notes done lately, or in the bin, each of which can be opened again.
import 'package:flutter/material.dart';

import 'format.dart';
import 'regia.dart';

class DonePage extends StatefulWidget {
  const DonePage({
    super.key,
    required this.notes,
    required this.reopen,
    this.bin = false,
  });

  /// These were discarded, not done.
  final bool bin;

  final List<Note> notes;

  /// Opens a note again; false when it was refused.
  final Future<bool> Function(Note) reopen;

  @override
  State<DonePage> createState() => _DonePageState();
}

class _DonePageState extends State<DonePage> {
  late final _notes = [...widget.notes];

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: Text(widget.bin ? 'Cestino' : 'Cose fatte')),
    body: _notes.isEmpty
        ? Center(child: Text(widget.bin ? 'Vuoto.' : 'Ancora niente.'))
        : ListView(
            children: [
              if (widget.bin)
                const ListTile(
                  subtitle: Text(
                    'Dopo 30 giorni il testo sparisce per sempre, anche dai telefoni della famiglia che lo hanno. '
                    'I backup già salvati lo conservano.',
                  ),
                ),
              for (final n in _notes)
                ListTile(
                  leading: Icon(
                    widget.bin ? Icons.delete_outline : Icons.check,
                  ),
                  title: Text(n.text),
                  subtitle: Text(
                    [
                      if (n.doneAt != null) when(n.doneAt!),
                      if (n.assignedTo != null && !n.mine)
                        'affidata a ${n.assignedTo}',
                    ].join(' · '),
                  ),
                  trailing: TextButton(
                    onPressed: () async {
                      if (await widget.reopen(n) && mounted) {
                        setState(() => _notes.remove(n));
                      }
                    },
                    child: Text(widget.bin ? 'Ripristina' : 'Riapri'),
                  ),
                ),
            ],
          ),
  );
}
