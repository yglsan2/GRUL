import 'package:flutter/material.dart';

import 'services/apps_channel.dart';
import 'services/security_channel.dart';

/// Centre sécurité / confidentialité de Grulphone.
/// Inspiré de GrapheneOS (toggle réseau par app), /e/ OS (tableau de bord privacy)
/// et LineageOS (Privacy Guard / audit des permissions).
class SecurityCenterPage extends StatefulWidget {
  const SecurityCenterPage({super.key});

  @override
  State<SecurityCenterPage> createState() => _SecurityCenterPageState();
}

class _SecurityCenterPageState extends State<SecurityCenterPage> {
  late Future<List<PermissionAuditEntry>> _audit;
  late Future<Map<String, dynamic>> _engine;
  late Future<List<InstalledApp>> _apps;
  bool _firewall = false;
  final Set<String> _blocked = {};

  @override
  void initState() {
    super.initState();
    _audit = SecurityChannel.auditPermissions();
    _engine = SecurityChannel.engineInfo();
    _apps = AppsChannel.listApps();
    _loadFirewallState();
  }

  Future<void> _loadFirewallState() async {
    final active = await SecurityChannel.firewallActive();
    final blocked = await SecurityChannel.blockedPackages();
    if (mounted) {
      setState(() {
        _firewall = active;
        _blocked
          ..clear()
          ..addAll(blocked);
      });
    }
  }

  Future<void> _applyFirewall() async {
    if (_firewall) {
      await SecurityChannel.requestVpn();
    }
    await SecurityChannel.setFirewall(enable: _firewall, blockedPackages: _blocked.toList());
    await _loadFirewallState();
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Scaffold(
      appBar: AppBar(title: const Text('Sécurité & confidentialité')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          // --- Moteur natif ---
          FutureBuilder<Map<String, dynamic>>(
            future: _engine,
            builder: (context, snap) {
              final info = snap.data ?? const {};
              final engine = info['engine']?.toString() ?? 'inconnu';
              final native = info['native'] == true;
              return _SectionCard(
                icon: Icons.speed,
                title: 'Moteur système',
                child: ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: Icon(native ? Icons.bolt : Icons.info_outline, color: native ? Colors.green : scheme.secondary),
                  title: Text(engine),
                  subtitle: Text(native
                      ? 'Cœur Rust natif : calculs hors du thread UI, démarrage rapide.'
                      : 'Fallback Kotlin (compilez core-rs pour activer le cœur Rust).'),
                ),
              );
            },
          ),
          const SizedBox(height: 12),

          // --- Pare-feu par app (idée GrapheneOS) ---
          _SectionCard(
            icon: Icons.shield,
            title: 'Pare-feu par app',
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                SwitchListTile(
                  contentPadding: EdgeInsets.zero,
                  title: const Text('Bloquer Internet app par app'),
                  subtitle: const Text('VPN local : aucune donnée ne quitte l\'appareil pour les apps bloquées.'),
                  value: _firewall,
                  onChanged: (v) => setState(() => _firewall = v),
                ),
                if (_firewall) ...[
                  const SizedBox(height: 4),
                  const Text('Apps sans Internet :', style: TextStyle(fontWeight: FontWeight.w600)),
                  const SizedBox(height: 6),
                  FutureBuilder<List<InstalledApp>>(
                    future: _apps,
                    builder: (context, snap) {
                      final apps = snap.data ?? const [];
                      if (apps.isEmpty) return const Text('Chargement…');
                      return Wrap(
                        spacing: 8,
                        runSpacing: 8,
                        children: apps.map((a) {
                          final blocked = _blocked.contains(a.package);
                          return FilterChip(
                            label: Text(a.label),
                            selected: blocked,
                            onSelected: (sel) => setState(() {
                              sel ? _blocked.add(a.package) : _blocked.remove(a.package);
                            }),
                          );
                        }).toList(),
                      );
                    },
                  ),
                ],
                const SizedBox(height: 8),
                FilledButton.icon(
                  onPressed: _applyFirewall,
                  icon: const Icon(Icons.check),
                  label: const Text('Appliquer le pare-feu'),
                ),
              ],
            ),
          ),
          const SizedBox(height: 12),

          // --- Audit des permissions (Privacy Guard façon LineageOS) ---
          _SectionCard(
            icon: Icons.visibility,
            title: 'Audit des permissions',
            child: FutureBuilder<List<PermissionAuditEntry>>(
              future: _audit,
              builder: (context, snap) {
                if (snap.connectionState == ConnectionState.waiting) {
                  return const Padding(
                    padding: EdgeInsets.all(12),
                    child: Center(child: CircularProgressIndicator()),
                  );
                }
                final entries = (snap.data ?? const [])
                  ..sort((a, b) => b.score.compareTo(a.score));
                if (entries.isEmpty) return const Text('Aucune app auditée.');
                return Column(
                  children: entries.take(30).map((e) {
                    final color = e.score >= 60
                        ? Colors.red
                        : e.score >= 30
                            ? Colors.orange
                            : Colors.green;
                    return ListTile(
                      contentPadding: EdgeInsets.zero,
                      leading: CircleAvatar(
                        backgroundColor: color.withValues(alpha: 0.15),
                        child: Text('${e.score}', style: TextStyle(color: color, fontWeight: FontWeight.bold)),
                      ),
                      title: Text(e.package, maxLines: 1, overflow: TextOverflow.ellipsis),
                      subtitle: Text('${e.permissionCount} permission(s) demandée(s)'),
                    );
                  }).toList(),
                );
              },
            ),
          ),
          const SizedBox(height: 12),

          // --- Bonnes pratiques embarquées ---
          _SectionCard(
            icon: Icons.privacy_tip,
            title: 'Bonnes pratiques actives',
            child: const Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                _PracticeRow('Degooglé par défaut', 'Aucun service Google requis pour utiliser Grulphone.'),
                _PracticeRow('MAC Wi-Fi aléatoire', 'Android active la randomisation MAC par réseau depuis Android 10.'),
                _PracticeRow('Apps isolées (sandbox)', 'Chaque app Android tourne dans son propre bac à sable.'),
                _PracticeRow('Mises à jour signées', 'Les APK Grulphone sont signées ; verified boot conseillé sur l\'appareil.'),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _SectionCard extends StatelessWidget {
  final IconData icon;
  final String title;
  final Widget child;

  const _SectionCard({required this.icon, required this.title, required this.child});

  @override
  Widget build(BuildContext context) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(children: [
              Icon(icon, size: 20),
              const SizedBox(width: 8),
              Text(title, style: const TextStyle(fontSize: 16, fontWeight: FontWeight.w700)),
            ]),
            const Divider(height: 20),
            child,
          ],
        ),
      ),
    );
  }
}

class _PracticeRow extends StatelessWidget {
  final String title;
  final String subtitle;

  const _PracticeRow(this.title, this.subtitle);

  @override
  Widget build(BuildContext context) {
    return ListTile(
      contentPadding: EdgeInsets.zero,
      leading: const Icon(Icons.check_circle, color: Colors.green),
      title: Text(title),
      subtitle: Text(subtitle),
    );
  }
}
