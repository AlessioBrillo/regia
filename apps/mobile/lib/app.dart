// The app shell: theme, language, and which of the start error, the first-run page or the home page is shown.
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';

import 'backup.dart';
import 'home.dart';
import 'onboarding.dart';
import 'places.dart';
import 'regia.dart';
import 'reminders.dart';
import 'share.dart';

class RegiaApp extends StatefulWidget {
  const RegiaApp({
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
    this.startError,
    this.showOnboarding = false,
    this.onOnboarded,
  });

  final Regia regia;
  final Future<void> Function()? askExact;

  /// Whether reminders ring at their minute, and the system page that allows it.
  final Future<bool> Function()? exactAllowed;
  final Future<void> Function()? allowExact;
  final Future<void> Function(List<Note>, [Nudge?]) sync;

  /// Saved shops and the background family sync; null where the phone features are not there (tests).
  final PlaceStore? places;

  /// Where backups are saved and read; null where there are no file dialogs (tests).
  final BackupFiles? backupFiles;

  /// Text from and to other apps; null where there is no share sheet.
  final ShareBridge? share;
  final Future<void> Function(bool inFamily)? planSync;
  final String? startError;
  final bool showOnboarding;
  final VoidCallback? onOnboarded;

  @override
  State<RegiaApp> createState() => _RegiaAppState();
}

class _RegiaAppState extends State<RegiaApp> {
  late bool _onboarding = widget.showOnboarding;

  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'Regìa',
    theme: ThemeData(colorSchemeSeed: Colors.teal, useMaterial3: true),
    locale: const Locale('it'),
    supportedLocales: const [Locale('it'), Locale('en')],
    localizationsDelegates: GlobalMaterialLocalizations.delegates,
    home: widget.startError != null
        ? Scaffold(
            body: Center(
              child: Padding(
                padding: const EdgeInsets.all(24),
                child: Text(widget.startError!, textAlign: TextAlign.center),
              ),
            ),
          )
        : _onboarding
        ? Onboarding(
            onDone: () {
              widget.onOnboarded?.call();
              setState(() => _onboarding = false);
            },
          )
        : HomePage(
            regia: widget.regia,
            sync: widget.sync,
            askExact: widget.askExact,
            exactAllowed: widget.exactAllowed,
            allowExact: widget.allowExact,
            places: widget.places,
            backupFiles: widget.backupFiles,
            share: widget.share,
            planSync: widget.planSync,
          ),
  );
}
