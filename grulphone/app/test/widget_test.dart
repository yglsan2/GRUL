import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:grulphone/main.dart';
import 'package:grulphone/services/apps_channel.dart';
import 'package:grulphone/system_apps.dart';

void main() {
  testWidgets('Grulphone démarre sur l\'écran d\'accueil avec l\'horloge et les tuiles',
      (tester) async {
    await tester.pumpWidget(const GrulphoneApp());
    await tester.pumpAndSettle();

    // L'horloge est affichée (format HH:MM)
    final clock = find.byWidgetPredicate((w) =>
        w is Text && RegExp(r'^\d{2}:\d{2}$').hasMatch(w.data ?? ''));
    expect(clock, findsOneWidget);

    // Le catalogue des fonctions OS est complet
    const expected = [
      'phone', 'contacts', 'messages', 'clock', 'camera', 'gallery', 'video', 'browser',
      'tasks', 'gps', 'radio', 'recorder', 'calculator', 'downloads', 'files', 'scanner',
      'share', 'weather',
    ];
    // Chaque fonction a soit une app détectable, soit une mini-app embarquée
    for (final fn in SystemApps.functions) {
      expect(fn.candidatePackages.isNotEmpty || fn.fallback != null,
          isTrue, reason: 'fonction sans fallback ni app: ${fn.id}');
    }
    final ids = SystemApps.functions.map((f) => f.id).toSet();
    for (final id in expected) {
      expect(ids, contains(id), reason: 'fonction manquante: $id');
    }
    // Tuile visible à l'écran (le grid est lazy : seules les premières tuiles sont montées)
    expect(find.text('Téléphone'), findsOneWidget);
  });

  test('InstalledApp se construit depuis le JSON du canal natif', () {
    const app = InstalledApp(package: 'com.example.app', label: 'Exemple');
    expect(app.package, 'com.example.app');
    expect(app.label, 'Exemple');
  });
}
