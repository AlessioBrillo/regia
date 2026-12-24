import 'package:flutter/material.dart';

import 'home.dart' show example;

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
          for (final (icon, text) in const [
            (
              Icons.chat_bubble_outline,
              'Dillo una volta: «$example». Regìa propone promemoria e lista della spesa, tu confermi.',
            ),
            (
              Icons.lock_outline,
              'Tutto resta su questo telefono: niente account, niente cloud. Se crei una famiglia, la spesa e i '
                  'promemoria che assegni passano, cifrati, dal vostro server. Se cambi telefono serve un backup '
                  'cifrato: è il pulsante in alto.',
            ),
            (
              Icons.do_not_disturb_on_outlined,
              'Puoi scrivere gli impegni di casa, anche visite, scuola e bollette. Non scrivere referti o diagnosi, '
                  'password, numeri di conto o di carta, documenti d\'identità.',
            ),
            (
              Icons.notifications_none,
              'Consenti le notifiche (e, se Android lo chiede, «Sveglie e promemoria»): '
                  'servono perché i promemoria arrivino in orario.',
            ),
          ])
            ListTile(
              contentPadding: EdgeInsets.zero,
              leading: Icon(icon),
              title: Text(text),
            ),
          const SizedBox(height: 24),
          FilledButton(onPressed: onDone, child: const Text('Inizia')),
        ],
      ),
    ),
  );
}
