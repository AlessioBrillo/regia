// The notes done lately, each of which can be opened again.
import 'package:flutter/material.dart';

import 'format.dart';
import 'regia.dart';

class DonePage extends StatefulWidget {
  const DonePage({super.key, required this.notes, required this.reopen});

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
    appBar: AppBar(title: const Text('Cose fatte')),
    body: _notes.isEmpty
        ? const Center(child: Text('Ancora niente.'))
        : ListView(
            children: [
              for (final n in _notes)
                ListTile(
                  leading: const Icon(Icons.check),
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
                    child: const Text('Riapri'),
                  ),
                ),
            ],
          ),
  );
}
