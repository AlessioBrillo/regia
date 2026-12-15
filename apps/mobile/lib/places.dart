// "Luoghi della spesa": shops the person saves by standing in them. A place is a name and a system geofence on this
// phone; nothing about it is stored by the app, synced or sent (threat model, MVP-4 location).
import 'package:flutter/material.dart';
import 'package:geolocator/geolocator.dart';
import 'package:native_geofence/native_geofence.dart';

import 'background.dart';

/// Why a place could not be saved; [kind] is mapped to Italian by [placeError].
class PlaceError implements Exception {
  PlaceError(this.kind);
  final String kind;
}

String placeError(PlaceError e) => switch (e.kind) {
  'denied' =>
    'Senza il permesso di posizione non posso avvisarti vicino al negozio. Il resto di Regìa funziona lo stesso.',
  'settings' =>
    'Il permesso di posizione è stato negato: puoi darlo da Impostazioni › App › Regìa › Autorizzazioni, '
        'scegliendo «Consenti sempre».',
  'services_off' => 'Attiva la posizione del telefono e riprova.',
  'duplicate' => 'Hai già un luogo con questo nome.',
  _ => 'Non sono riuscito a salvare il luogo.',
};

/// What the section needs from the phone, so a test can stand in for the GPS and the geofences.
class PlaceStore {
  const PlaceStore({
    required this.names,
    required this.addHere,
    required this.remove,
  });

  final Future<List<String>> Function() names;

  /// Saves the current position as a place called the given name. Throws [PlaceError].
  final Future<void> Function(String) addHere;
  final Future<void> Function(String) remove;
}

/// The real thing: Android location and system geofences. The geofence registry is the only place store.
PlaceStore nativePlaces() {
  final fences = NativeGeofenceManager.instance;
  var ready = false;
  Future<void> init() async {
    if (ready) return;
    await fences.initialize();
    ready = true;
  }

  return PlaceStore(
    names: () async {
      await init();
      return [
        for (final g in await fences.getRegisteredGeofences()) ?placeName(g.id),
      ];
    },
    addHere: (name) async {
      try {
        await init();
        if (!await Geolocator.isLocationServiceEnabled()) {
          throw PlaceError('services_off');
        }
        var permission = await Geolocator.checkPermission();
        if (permission != LocationPermission.always) {
          permission = await Geolocator.requestPermission();
        }
        if (permission == LocationPermission.deniedForever) {
          throw PlaceError('settings');
        }
        if (permission != LocationPermission.always) {
          throw PlaceError('denied');
        }
        final here = await Geolocator.getCurrentPosition();
        await fences.createGeofence(
          Geofence(
            id: placeId(name),
            location: Location(
              latitude: here.latitude,
              longitude: here.longitude,
            ),
            radiusMeters: placeRadiusMeters,
            triggers: {GeofenceEvent.enter},
            iosSettings: const IosGeofenceSettings(initialTrigger: false),
            // No trigger for a place the person is already in when saving it.
            androidSettings: const AndroidGeofenceSettings(initialTriggers: {}),
          ),
          onPlaceEntered,
        );
      } on PlaceError {
        rethrow;
      } on Object {
        throw PlaceError('failed');
      }
    },
    remove: (name) async {
      await init();
      await fences.removeGeofenceById(placeId(name));
    },
  );
}

class PlacesSection extends StatefulWidget {
  const PlacesSection({super.key, required this.store, required this.say});

  final PlaceStore store;
  final void Function(String) say;

  @override
  State<PlacesSection> createState() => _PlacesSectionState();
}

class _PlacesSectionState extends State<PlacesSection> {
  List<String> _names = [];
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    try {
      final names = await widget.store.names();
      if (mounted) setState(() => _names = names);
    } on Object {
      // The registry is unreadable: the section shows no places and adding still reports its own error.
    }
  }

  Future<void> _add() async {
    final name = await _askName();
    if (name == null || !mounted) return;
    if (_names.contains(name)) {
      return widget.say(placeError(PlaceError('duplicate')));
    }
    setState(() => _busy = true);
    try {
      await widget.store.addHere(name);
    } on PlaceError catch (e) {
      widget.say(placeError(e));
    }
    if (mounted) setState(() => _busy = false);
    await _load();
  }

  /// Says what the permission is for before Android asks, then the name. Null when dismissed.
  Future<String?> _askName() {
    final field = TextEditingController();
    return showDialog<String>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Aggiungi questo posto'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const Text(
              'Sei nel negozio? Dagli un nome. Per avvisarti quando ci passi vicino, anche con l\'app chiusa, '
              'Regìa usa la posizione del telefono: Android ti chiederà «Consenti sempre». '
              'La posizione resta su questo telefono e non viene inviata a nessuno.',
            ),
            TextField(
              controller: field,
              autofocus: true,
              decoration: const InputDecoration(labelText: 'Nome del negozio'),
              textCapitalization: TextCapitalization.sentences,
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('Annulla'),
          ),
          FilledButton(
            onPressed: () {
              final name = field.text.trim();
              if (name.isNotEmpty) Navigator.pop(context, name);
            },
            child: const Text('Salva qui'),
          ),
        ],
      ),
    );
  }

  Future<void> _remove(String name) async {
    try {
      await widget.store.remove(name);
    } on Object {
      widget.say('Non sono riuscito a togliere il luogo.');
    }
    await _load();
  }

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      const ListTile(
        title: Text('Luoghi della spesa'),
        subtitle: Text(
          'Ti avviso quando passi vicino, se in lista c\'è qualcosa. La posizione non lascia il telefono.',
        ),
      ),
      for (final n in _names)
        ListTile(
          leading: const Icon(Icons.place),
          title: Text(n),
          trailing: IconButton(
            icon: const Icon(Icons.delete_outline),
            tooltip: 'Togli $n',
            onPressed: () => _remove(n),
          ),
        ),
      if (_names.length < maxPlaces)
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16),
          child: OutlinedButton.icon(
            onPressed: _busy ? null : _add,
            icon: const Icon(Icons.add_location_alt_outlined),
            label: const Text('Aggiungi questo posto'),
          ),
        ),
    ],
  );
}
