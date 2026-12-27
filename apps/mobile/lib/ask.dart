// Questions about one's own notes. The answer is always a list of notes, never a sentence made up; how the question was
// read is written above it.
import 'package:flutter/material.dart';

import 'agenda.dart';
import 'format.dart';
import 'regia.dart';

/// What an empty page offers to ask.
const _examples = [
  'Cosa ho questa settimana?',
  'Cosa devo fare oggi?',
  'Cosa ho fatto la settimana scorsa?',
];

class AskPage extends StatefulWidget {
  const AskPage({super.key, required this.ask, required this.onTap});

  /// Null when the core refused; it has said why.
  final Future<Answer?> Function(String) ask;
  final Future<void> Function(Note) onTap;

  @override
  State<AskPage> createState() => _AskPageState();
}

class _AskPageState extends State<AskPage> {
  final _input = TextEditingController();
  Answer? _answer;

  @override
  void dispose() {
    _input.dispose();
    super.dispose();
  }

  Future<void> _ask([String? text]) async {
    if (text != null) _input.text = text;
    if (_input.text.trim().isEmpty) return;
    final answer = await widget.ask(_input.text);
    if (mounted && answer != null) setState(() => _answer = answer);
  }

  @override
  Widget build(BuildContext context) {
    final a = _answer;
    return Scaffold(
      appBar: AppBar(
        title: TextField(
          controller: _input,
          autofocus: true,
          textInputAction: TextInputAction.search,
          onSubmitted: (_) => _ask(),
          decoration: const InputDecoration(
            hintText: 'Chiedi o cerca…',
            border: InputBorder.none,
          ),
        ),
        actions: [
          IconButton(
            tooltip: 'Cerca',
            icon: const Icon(Icons.search),
            onPressed: _ask,
          ),
        ],
      ),
      body: ListView(
        children: [
          if (a == null)
            for (final e in _examples)
              ListTile(
                leading: const Icon(Icons.lightbulb_outline),
                title: Text(e),
                onTap: () => _ask(e),
              )
          else ...[
            ListTile(
              title: Text(
                a.loose
                    ? 'Non ho trovato proprio questo. Con queste parole:'
                    : switch (a.found.length) {
                        0 => 'Niente.',
                        1 => 'Una cosa',
                        final n => '$n cose',
                      },
              ),
              subtitle: a.loose ? null : Text(a.reading),
            ),
            for (final (:note, :at) in a.found)
              ListTile(
                leading: Icon(
                  note.appointment != null
                      ? Icons.event
                      : note.done
                      ? Icons.check
                      : Icons.circle_outlined,
                  semanticLabel: note.appointment != null
                      ? 'Impegno'
                      : note.done
                      ? 'Fatto'
                      : 'Da fare',
                ),
                title: Text(note.text),
                subtitle: Text(
                  [
                    at == null ? 'senza data' : when(at),
                    if (note.repeat != null) note.repeat!.label,
                    ?people(note),
                  ].join(' · '),
                ),
                onTap: note.done
                    ? null
                    : () async {
                        await widget.onTap(note);
                        await _ask();
                      },
              ),
          ],
        ],
      ),
    );
  }
}
