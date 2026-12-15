// The places section against a fake phone: adding by name, the refusals in words, removing, the limit.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:regia/background.dart';
import 'package:regia/places.dart';

class FakePhone {
  final names = <String>[];
  PlaceError? refuse;

  PlaceStore get store => PlaceStore(
    names: () async => [...names],
    addHere: (n) async {
      if (refuse != null) throw refuse!;
      names.add(n);
    },
    remove: (n) async => names.remove(n),
  );
}

Future<List<String>> pump(WidgetTester tester, FakePhone phone) async {
  final said = <String>[];
  await tester.pumpWidget(
    MaterialApp(
      home: Scaffold(
        body: SingleChildScrollView(
          child: PlacesSection(store: phone.store, say: said.add),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
  return said;
}

Future<void> addPlace(WidgetTester tester, String name) async {
  await tester.tap(find.text('Aggiungi questo posto'));
  await tester.pumpAndSettle();
  await tester.enterText(find.byType(TextField), name);
  await tester.tap(find.text('Salva qui'));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('a place is saved by name and listed', (tester) async {
    final phone = FakePhone();
    await pump(tester, phone);
    // The dialog says what the permission is for, before Android asks.
    await tester.tap(find.text('Aggiungi questo posto'));
    await tester.pumpAndSettle();
    expect(find.textContaining('non viene inviata a nessuno'), findsOneWidget);
    await tester.tap(find.text('Annulla'));
    await tester.pumpAndSettle();
    expect(phone.names, isEmpty);

    await addPlace(tester, 'Esselunga');
    expect(phone.names, ['Esselunga']);
    expect(find.text('Esselunga'), findsOneWidget);
  });

  testWidgets('a refused permission is explained, not hidden', (tester) async {
    final phone = FakePhone()..refuse = PlaceError('denied');
    final said = await pump(tester, phone);
    await addPlace(tester, 'Coop');
    expect(said.single, contains('Il resto di Regìa funziona lo stesso'));
    expect(find.text('Coop'), findsNothing);
  });

  testWidgets('a place can be removed', (tester) async {
    final phone = FakePhone()..names.add('Coop');
    await pump(tester, phone);
    await tester.tap(find.byTooltip('Togli Coop'));
    await tester.pumpAndSettle();
    expect(phone.names, isEmpty);
  });

  testWidgets('the same name twice is refused before asking the GPS', (
    tester,
  ) async {
    final phone = FakePhone()..names.add('Coop');
    final said = await pump(tester, phone);
    await addPlace(tester, 'Coop');
    expect(said.single, 'Hai già un luogo con questo nome.');
    expect(phone.names, ['Coop']);
  });

  testWidgets('at the limit there is no add button', (tester) async {
    final phone = FakePhone()
      ..names.addAll([for (var i = 0; i < maxPlaces; i++) 'Negozio $i']);
    await pump(tester, phone);
    expect(find.text('Aggiungi questo posto'), findsNothing);
  });
}
