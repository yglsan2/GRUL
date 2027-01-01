import 'dart:async';

import 'package:flutter/material.dart';

import 'apps_drawer.dart';
import 'live_page.dart';
import 'os_install_page.dart';
import 'security_center.dart';
import 'services/apps_channel.dart';
import 'system_apps.dart';

/// Écran d'accueil de Grulphone : démarrage immédiat, tout à portée de doigt.
class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  late Timer _timer;
  DateTime _now = DateTime.now();
  bool _drawerOpen = false;

  static const _months = [
    'janvier', 'février', 'mars', 'avril', 'mai', 'juin',
    'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre'
  ];
  static const _days = [
    'lundi', 'mardi', 'mercredi', 'jeudi', 'vendredi', 'samedi', 'dimanche'
  ];

  @override
  void initState() {
    super.initState();
    _timer = Timer.periodic(const Duration(seconds: 1), (_) {
      if (mounted) setState(() => _now = DateTime.now());
    });
    // Pré-chargement du tiroir d'apps en arrière-plan : il s'ouvre instantanément
    AppsChannel.listApps();
  }

  @override
  void dispose() {
    _timer.cancel();
    super.dispose();
  }

  String get _clock =>
      '${_now.hour.toString().padLeft(2, '0')}:${_now.minute.toString().padLeft(2, '0')}';

  String get _date =>
      '${_days[_now.weekday - 1]} ${_now.day} ${_months[_now.month - 1]} ${_now.year}';

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Scaffold(
      body: Stack(
        children: [
          SafeArea(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  // Horloge géante : l'info utile en premier, zéro chargement
                  Text(
                    _clock,
                    style: theme.textTheme.displayLarge?.copyWith(
                      fontWeight: FontWeight.w200,
                      letterSpacing: -4,
                    ),
                  ),
                  Text(
                    _date,
                    style: theme.textTheme.titleMedium?.copyWith(
                      color: theme.colorScheme.onSurfaceVariant,
                    ),
                  ),
                  const SizedBox(height: 20),
                  // Catalogue complet des fonctions d'un OS Android-like :
                  // chaque tuile lance l'app installée connue, sinon la mini-app embarquée.
                  Expanded(
                    child: GridView.count(
                      crossAxisCount: 3,
                      mainAxisSpacing: 12,
                      crossAxisSpacing: 12,
                      children: [
                        ...SystemApps.functions.map((fn) => _QuickTile(
                              icon: fn.icon,
                              label: fn.label,
                              subtitle: '',
                              color: fn.color,
                              onTap: () => SystemApps.open(context, fn),
                            )),
                        _QuickTile(
                          icon: Icons.grid_view_rounded,
                          label: 'Toutes les apps',
                          subtitle: '',
                          color: Colors.indigo,
                          onTap: () => setState(() => _drawerOpen = true),
                        ),
                        _QuickTile(
                          icon: Icons.security,
                          label: 'Sécurité',
                          subtitle: '',
                          color: Colors.green,
                          onTap: () => Navigator.of(context).push(
                            MaterialPageRoute(builder: (_) => const SecurityCenterPage()),
                          ),
                        ),
                        _QuickTile(
                          icon: Icons.play_circle_fill,
                          label: 'Grulphone Live',
                          subtitle: '',
                          color: Colors.orange,
                          onTap: () => Navigator.of(context).push(
                            MaterialPageRoute(builder: (_) => const LivePage()),
                          ),
                        ),
                        _QuickTile(
                          icon: Icons.system_update_alt,
                          label: 'Grulphone OS',
                          subtitle: '',
                          color: Colors.deepPurple,
                          onTap: () => Navigator.of(context).push(
                            MaterialPageRoute(builder: (_) => const OsInstallPage()),
                          ),
                        ),
                      ],
                    ),
                  ),
                  const SizedBox(height: 12),
                  Center(
                    child: TextButton.icon(
                      onPressed: () => setState(() => _drawerOpen = true),
                      icon: const Icon(Icons.keyboard_arrow_up),
                      label: const Text('Ouvrir le tiroir d\'apps'),
                    ),
                  ),
                ],
              ),
            ),
          ),
          if (_drawerOpen)
            Positioned.fill(
              child: GestureDetector(
                onTap: () => setState(() => _drawerOpen = false),
                child: Container(color: Colors.black54),
              ),
            ),
          if (_drawerOpen)
            Positioned(
              left: 0,
              right: 0,
              bottom: 0,
              top: 80,
              child: Material(
                elevation: 16,
                borderRadius: const BorderRadius.vertical(top: Radius.circular(24)),
                child: const AppsDrawer(),
              ),
            ),
        ],
      ),
    );
  }
}

class _QuickTile extends StatelessWidget {
  final IconData icon;
  final String label;
  final String subtitle;
  final Color color;
  final VoidCallback onTap;

  const _QuickTile({
    required this.icon,
    required this.label,
    required this.subtitle,
    required this.color,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(20),
      child: Ink(
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(20),
          color: color.withValues(alpha: 0.14),
          border: Border.all(color: color.withValues(alpha: 0.4)),
        ),
        child: Padding(
          padding: const EdgeInsets.all(10),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(icon, size: 30, color: color),
              const SizedBox(height: 8),
              Text(label, style: const TextStyle(fontSize: 13, fontWeight: FontWeight.w600)),
              if (subtitle.isNotEmpty)
                Text(subtitle, style: TextStyle(fontSize: 11, color: Theme.of(context).colorScheme.onSurfaceVariant)),
            ],
          ),
        ),
      ),
    );
  }
}
