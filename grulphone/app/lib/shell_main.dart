// Entrée du shell Grulphone OS (cible Linux) : même UI que l'app Android,
// mais plein écran, lancée par le compositeur Wayland « cage » (kiosk).
// Build : flutter build linux --release, puis lancer sous cage.
import 'package:flutter/material.dart';
import 'package:intl/date_symbol_data_local.dart';

import 'home_screen.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  try {
    await initializeDateFormatting('fr_FR', null);
  } catch (_) {
    // locales déjà prêtes dans l'OS
  }
  runApp(const MaterialApp(
    debugShowCheckedModeBanner: false,
    home: HomeScreen(),
  ));
}
