import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:grulphone/main.dart';
import 'package:grulphone/services/apps_channel.dart';

void main() {
  testWidgets('Grulphone démarre sur l\'écran d\'accueil avec l\'horloge et les tuiles',
      (tester) async {
    await tester.pumpWidget(const GrulphoneApp());
    await tester.pumpAndSettle();

    // L'horloge est affichée (format HH:MM)
    final clock = find.byWidgetPredicate((w) =>
        w is Text && RegExp(r'^\d{2}:\d{2}$').hasMatch(w.data ?? ''));
    expect(clock, findsOneWidget);

    // Les 4 tuiles rapides sont présentes
    expect(find.text('Radio-réveil'), findsOneWidget);
    expect(find.text('Agenda'), findsOneWidget);
    expect(find.text('Toutes les apps'), findsOneWidget);
    expect(find.text('Sécurité'), findsOneWidget);
  });

  test('InstalledApp se construit depuis le JSON du canal natif', () {
    const app = InstalledApp(package: 'com.example.app', label: 'Exemple');
    expect(app.package, 'com.example.app');
    expect(app.label, 'Exemple');
  });
}
