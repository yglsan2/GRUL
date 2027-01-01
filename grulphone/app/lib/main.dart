import 'package:flutter/material.dart';
import 'package:intl/date_symbol_data_local.dart';

import 'home_screen.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  try {
    await initializeDateFormatting('fr_FR', null);
  } catch (_) {
    // Kdenza embarqué gère aussi ses locales ; on ignore si déjà initialisées
  }
  runApp(const GrulphoneApp());
}

/// Grulphone — lanceur Android rapide, façon GRUL (Debian-like, cœur natif Go/Rust).
class GrulphoneApp extends StatelessWidget {
  const GrulphoneApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Grulphone',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFF7C4DFF),
          brightness: Brightness.dark,
        ),
        useMaterial3: true,
      ),
      home: const HomeScreen(),
    );
  }
}
