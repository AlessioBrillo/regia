import 'package:flutter/material.dart';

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
            'promemoria che assegni passano, cifrati, dal vostro server di casa. Per non perdere '
            'tutto se cambi telefono, crea un backup cifrato dal pulsante in alto: serve un codice di recupero '
            'che custodisci tu.',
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
