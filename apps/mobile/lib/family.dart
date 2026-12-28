// The family tab: create or join, approve with a code read aloud, remove, and see what is still to send.
import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'format.dart' show when;
import 'regia.dart';

const _shared =
    'La tua lista della spesa e i promemoria che assegni saranno visibili alla famiglia. '
    'Le note restano solo su questo telefono.';

class FamilyTab extends StatefulWidget {
  const FamilyTab({
    super.key,
    required this.regia,
    required this.family,
    required this.guard,
    required this.say,
    required this.onChanged,
    required this.onSync,
  });

  final Regia regia;
  final Family? family;

  /// Runs an action and turns a refusal into a message; null when it was refused.
  final Future<T?> Function<T>(FutureOr<T> Function()) guard;
  final void Function(String) say;
  final Future<void> Function() onChanged;
  final Future<void> Function() onSync;

  @override
  State<FamilyTab> createState() => _FamilyTabState();
}

class _FamilyTabState extends State<FamilyTab> {
  List<Joiner> _pending = [];
  bool _busy = false;

  /// What was typed in a form that failed, by its title: nobody types a long key twice.
  final _typed = <String, List<String>>{};

  Regia get _regia => widget.regia;

  /// One network action at a time; true when it succeeded.
  Future<bool> _run(Future<void> Function() action) async {
    if (_busy) return false;
    setState(() => _busy = true);
    final ok = await widget.guard(() async {
      await action();
      return true;
    });
    if (mounted) setState(() => _busy = false);
    return ok == true;
  }

  /// A small form; null when dismissed.
  Future<List<String>?> _ask(
    String title,
    String note,
    List<String> labels,
    String confirm,
  ) {
    final values = _typed[title] ??= List.filled(labels.length, '');
    return showDialog<List<String>>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(title),
        content: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(note),
              for (var i = 0; i < labels.length; i++)
                TextFormField(
                  initialValue: values[i],
                  decoration: InputDecoration(labelText: labels[i]),
                  autocorrect: false,
                  onChanged: (v) => values[i] = v,
                ),
            ],
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('Annulla'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, values),
            child: Text(confirm),
          ),
        ],
      ),
    );
  }

  /// The relay answers a wrong key and a used invite as it answers a removed phone: here it can only be [kind].
  Future<void> _refused(String kind, Future<void> action) async {
    try {
      await action;
    } on RegiaError catch (e) {
      throw e.kind == 'removed' ? RegiaError(kind, e.message) : e;
    }
  }

  Future<void> _create() async {
    final v = await _ask('Crea la famiglia', _shared, [
      'Indirizzo del server (https://…)',
      'Chiave di creazione',
      'Il tuo nome',
    ], 'Crea');
    if (v == null) return;
    if (await _run(
      () => _refused('wrong_key', _regia.createFamily(v[0], v[1], v[2])),
    )) {
      _typed.clear();
      await widget.onChanged();
    }
  }

  Future<void> _join() async {
    final v = await _ask('Entra in famiglia', _shared, [
      'Incolla il codice di invito',
    ], 'Entra');
    if (v == null) return;
    if (await _run(() => _refused('used_invite', _regia.joinFamily(v[0])))) {
      _typed.clear();
      await widget.onChanged();
    }
  }

  Future<void> _invite() async {
    String? code;
    if (!await _run(() async => code = await _regia.invite())) return;
    if (!mounted) return;
    await showDialog<void>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Invito per una persona'),
        content: const Text(
          'Vale una volta sola, per due giorni. Mandalo solo a chi vuoi far entrare: '
          'poi ti leggerà un codice di 8 cifre.',
        ),
        actions: [
          FilledButton(
            onPressed: () {
              Clipboard.setData(ClipboardData(text: code!));
              Navigator.pop(context);
              widget.say('Invito copiato: incollalo in un messaggio.');
            },
            child: const Text('Copia invito'),
          ),
        ],
      ),
    );
  }

  Future<void> _check() async {
    await _run(() async {
      final pending = await _regia.pendingMembers();
      if (mounted) setState(() => _pending = pending);
      if (pending.isEmpty) widget.say('Nessuna richiesta in attesa.');
    });
  }

  Future<void> _approve(Joiner j) async {
    final v = await _ask(
      'Codice ${j.code}',
      'Fatti leggere il codice dalla persona, di persona o al telefono. Approva solo se è identico. '
          'Se è un nuovo telefono di qualcuno già in famiglia, usa lo stesso nome.',
      ['Nome'],
      'Il codice è identico: approva',
    );
    if (v == null) return;
    if (await _run(() => _regia.approveMember(j.device, v[0]))) {
      if (mounted) setState(() => _pending = []);
      await widget.onChanged();
    }
  }

  Future<bool> _sure(String title, String detail, String confirm) async =>
      await showDialog<bool>(
        context: context,
        builder: (context) => AlertDialog(
          title: Text(title),
          content: Text(detail),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context, false),
              child: const Text('Annulla'),
            ),
            FilledButton(
              onPressed: () => Navigator.pop(context, true),
              child: Text(confirm),
            ),
          ],
        ),
      ) ==
      true;

  Future<void> _remove(Member m) async {
    if (!await _sure(
      'Rimuovere ${m.name}?',
      'Non riceverà più nulla. Quello che ha già ricevuto resta sul suo telefono.',
      'Rimuovi',
    )) {
      return;
    }
    if (await _run(() => _regia.removeMember(m.device))) {
      await widget.onChanged();
    }
  }

  Future<void> _manage(Member m) async {
    final (title, text, ok) = m.admin
        ? (
            '${m.name} non gestisce più?',
            'Resta in famiglia, ma non potrà più invitare o rimuovere.',
            'Togli',
          )
        : (
            '${m.name} può gestire la famiglia?',
            'Potrà invitare e rimuovere chiunque, anche te. Serve se perdi il telefono: scegli un adulto di cui ti fidi.',
            'Sì',
          );
    if (!await _sure(title, text, ok)) return;
    if (await _run(() => _regia.manageMember(m.device, admin: !m.admin))) {
      await widget.onChanged();
    }
  }

  Future<void> _delete() async {
    if (!await _sure(
      'Eliminare la famiglia?',
      'Il server cancella tutto e nessuno potrà più sincronizzare. Spesa e promemoria già arrivati restano su ogni '
          'telefono. Non si può annullare.',
      'Elimina',
    )) {
      return;
    }
    if (await _run(_regia.deleteFamily)) await widget.onChanged();
  }

  Future<void> _leave() async {
    if (!await _sure(
      'Lasciare la famiglia?',
      'Questo telefono smette di condividere; lista e note restano. '
          'Chiedi a chi gestisce la famiglia di rimuoverti.',
      'Lascia',
    )) {
      return;
    }
    await widget.guard(_regia.leaveFamily);
    await widget.onChanged();
  }

  @override
  Widget build(BuildContext context) {
    final f = widget.family;
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        if (_busy) const LinearProgressIndicator(),
        if (f == null) ...[
          const Text(
            'Condividi la spesa e assegna promemoria a chi vive con te. Serve il server di casa vostra.',
          ),
          const SizedBox(height: 16),
          FilledButton(
            onPressed: _create,
            child: const Text('Crea la famiglia'),
          ),
          OutlinedButton(
            onPressed: _join,
            child: const Text('Entra con un invito'),
          ),
        ] else if (f.waiting) ...[
          const Text('Leggi questo codice a chi gestisce la famiglia:'),
          Text(
            f.code ?? '',
            textAlign: TextAlign.center,
            style: Theme.of(context).textTheme.displaySmall,
          ),
          const SizedBox(height: 16),
          FilledButton(
            onPressed: widget.onSync,
            child: const Text('Mi ha approvato: controlla'),
          ),
          TextButton(onPressed: _leave, child: const Text('Annulla richiesta')),
        ] else ...[
          if (f.removed)
            Card(
              child: ListTile(
                leading: const Icon(Icons.block),
                title: const Text('Non fai più parte della famiglia'),
                subtitle: Text('Modifiche mai inviate: ${f.unsent}'),
              ),
            ),
          for (final m in f.members)
            ListTile(
              leading: const Icon(Icons.person),
              title: Text(m.me ? '${m.name} (tu)' : m.name),
              subtitle: m.admin ? const Text('Gestisce la famiglia') : null,
              trailing: f.admin && !m.me
                  ? Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        if (m.admin ||
                            f.members.where((m) => m.admin).length < 2)
                          IconButton(
                            icon: Icon(
                              m.admin
                                  ? Icons.manage_accounts
                                  : Icons.manage_accounts_outlined,
                            ),
                            tooltip: m.admin
                                ? 'Togli la gestione a ${m.name}'
                                : 'Fai gestire anche a ${m.name}',
                            onPressed: () => _manage(m),
                          ),
                        IconButton(
                          icon: const Icon(Icons.person_remove),
                          tooltip: 'Rimuovi ${m.name}',
                          onPressed: () => _remove(m),
                        ),
                      ],
                    )
                  : null,
            ),
          if (f.admin &&
              f.members.length > 1 &&
              f.members.where((m) => m.admin).length < 2)
            const ListTile(
              leading: Icon(Icons.info_outline),
              title: Text('Gestisci solo tu'),
              subtitle: Text(
                'Se perdi questo telefono nessuno potrà più invitare o rimuovere. Fai gestire la famiglia anche a un altro adulto.',
              ),
            ),
          if (f.admin) ...[
            FilledButton.icon(
              onPressed: _invite,
              icon: const Icon(Icons.person_add),
              label: const Text('Invita'),
            ),
            OutlinedButton(
              onPressed: _check,
              child: const Text('Vedi chi chiede di entrare'),
            ),
            for (final j in _pending)
              Card(
                child: Column(
                  children: [
                    ListTile(
                      leading: const Icon(Icons.hourglass_top),
                      title: const Text('Chiede di entrare. Codice:'),
                      // On one line: it is read aloud and compared.
                      subtitle: FittedBox(
                        fit: BoxFit.scaleDown,
                        alignment: Alignment.centerLeft,
                        child: Text(
                          j.code,
                          style: Theme.of(context).textTheme.headlineMedium,
                        ),
                      ),
                    ),
                    OverflowBar(
                      children: [
                        FilledButton.tonal(
                          onPressed: () => _approve(j),
                          child: const Text('Controlla e approva'),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
          ],
          const Divider(),
          Text(
            [
              f.lastSync == null
                  ? 'Mai sincronizzato.'
                  : 'Ultima sincronizzazione: ${when(f.lastSync!)}.',
              if (f.unsent > 0) 'Da inviare: ${f.unsent}.',
            ].join(' '),
          ),
          TextButton(
            onPressed: widget.onSync,
            child: const Text('Sincronizza ora'),
          ),
          TextButton(
            onPressed: _leave,
            child: const Text('Lascia la famiglia'),
          ),
          if (f.admin && !f.removed)
            TextButton(
              onPressed: _delete,
              child: Text(
                'Elimina la famiglia',
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ),
        ],
      ],
    );
  }
}
