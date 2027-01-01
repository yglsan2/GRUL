import 'package:flutter/material.dart';

import 'os_install_page.dart';
import 'system_apps.dart';

/// Mode « Grulphone Live » : émulation complète de l'expérience Grulphone OS
/// dans l'app Android, pour essayer avant d'installer.
/// Toutes les fonctions sont réellement utilisables (calculatrice, météo,
/// scanner, magnétophone, partage…) — ce n'est pas une vidéo de démo.
class LivePage extends StatelessWidget {
  const LivePage({super.key});

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Scaffold(
      appBar: AppBar(
        title: const Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text('Grulphone'),
            SizedBox(width: 8),
            Chip(
              label: Text('MODE LIVE', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
              backgroundColor: Colors.orange,
              labelStyle: TextStyle(color: Colors.black),
            ),
          ],
        ),
      ),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(12),
            child: Text(
              'Essayez Grulphone OS ici, comme une app Android — chaque tuile fonctionne vraiment. '
              'Puis installez l\'OS complet sur l\'appareil.',
              textAlign: TextAlign.center,
              style: TextStyle(color: scheme.onSurfaceVariant),
            ),
          ),
          Expanded(
            child: GridView.count(
              crossAxisCount: 3,
              padding: const EdgeInsets.all(12),
              mainAxisSpacing: 12,
              crossAxisSpacing: 12,
              children: SystemApps.functions
                  .map((fn) => _LiveTile(fn: fn))
                  .toList(),
            ),
          ),
          SafeArea(
            child: Padding(
              padding: const EdgeInsets.all(12),
              child: FilledButton.icon(
                onPressed: () => Navigator.of(context).push(
                  MaterialPageRoute(builder: (_) => const OsInstallPage()),
                ),
                icon: const Icon(Icons.download_for_offline),
                label: const Text('Installer Grulphone OS sur cet appareil'),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _LiveTile extends StatelessWidget {
  final SystemFunction fn;

  const _LiveTile({required this.fn});

  @override
  Widget build(BuildContext context) {
    return InkWell(
      borderRadius: BorderRadius.circular(16),
      onTap: () => SystemApps.open(context, fn),
      child: Ink(
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(16),
          color: fn.color.withValues(alpha: 0.14),
          border: Border.all(color: fn.color.withValues(alpha: 0.4)),
        ),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(fn.icon, size: 32, color: fn.color),
            const SizedBox(height: 8),
            Text(fn.label, textAlign: TextAlign.center, style: const TextStyle(fontSize: 12, fontWeight: FontWeight.w600)),
          ],
        ),
      ),
    );
  }
}
