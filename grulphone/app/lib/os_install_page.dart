import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:url_launcher/url_launcher.dart';

import 'services/os_install_channel.dart';

/// Page « Installer Grulphone OS » — bouton unique, pré-vol automatique rapide,
/// puis commande prête à l'emploi.
///
/// Honnêteté : Android ne peut pas être désinstallé depuis une app (partition
/// system protégée) — le remplacement se fait au flash via fastboot. Ici, un tap
/// lance tous les contrôles en parallèle et prépare la commande exacte.
class OsInstallPage extends StatefulWidget {
  const OsInstallPage({super.key});

  @override
  State<OsInstallPage> createState() => _OsInstallPageState();
}

class _OsInstallPageState extends State<OsInstallPage> {
  static const _docUrl =
      'https://github.com/yglsan2/GRUL/tree/main/grulphone/os#installation-sur-appareil';
  static const _fastbootCmd =
      'fastboot flash grulphone grulphone-os.img && fastboot reboot';

  DeviceStatus? _status;
  bool _checking = false;
  bool _copied = false;

  @override
  void initState() {
    super.initState();
    _preflight(); // pré-vol dès l'ouverture : tout est prêt au tap
  }

  Future<void> _preflight() async {
    setState(() => _checking = true);
    final status = await OsInstallChannel.deviceStatus();
    if (mounted) {
      setState(() {
        _status = status;
        _checking = false;
      });
    }
  }

  Future<void> _onInstallPressed() async {
    if (_checking) return;
    await _preflight();
    if (!mounted) {
      return;
    }
    final yes = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Désinstaller Android et mettre Grulphone OS à la place ?'),
        content: const Text(
          'Le flash effacera définitivement Android ET toutes les données de l\'appareil. '
          'Sauvegardez photos, contacts et comptes avant de continuer.',
        ),
        actions: [
          TextButton(onPressed: () => Navigator.of(ctx).pop(false), child: const Text('Annuler')),
          FilledButton(onPressed: () => Navigator.of(ctx).pop(true), child: const Text('Oui, installer')),
        ],
      ),
    );
    if (yes != true || !mounted) return;
    _showReadySheet();
  }

  void _showReadySheet() {
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      builder: (ctx) => Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const Text('Prêt à installer', style: TextStyle(fontSize: 20, fontWeight: FontWeight.bold)),
            const SizedBox(height: 12),
            const Text('Depuis un PC, téléphone en mode bootloader, exécutez :'),
            const SizedBox(height: 8),
            SelectableText(_fastbootCmd, style: const TextStyle(fontFamily: 'monospace', fontSize: 13)),
            const SizedBox(height: 12),
            FilledButton.icon(
              onPressed: () async {
                await Clipboard.setData(const ClipboardData(text: _fastbootCmd));
                if (mounted) setState(() => _copied = true);
              },
              icon: const Icon(Icons.copy),
              label: Text(_copied ? 'Commande copiée ✓' : 'Copier la commande'),
            ),
            const SizedBox(height: 8),
            OutlinedButton.icon(
              onPressed: () => launchUrl(Uri.parse(_docUrl), mode: LaunchMode.externalApplication),
              icon: const Icon(Icons.menu_book),
              label: const Text('Procédure complète (image, déverrouillage, flash)'),
            ),
            const SizedBox(height: 8),
          ],
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final s = _status;
    return Scaffold(
      appBar: AppBar(title: const Text('Installer Grulphone OS')),
      body: ListView(
        padding: const EdgeInsets.all(20),
        children: [
          const Icon(Icons.system_update_alt, size: 72),
          const SizedBox(height: 12),
          const Text(
            'Installer Grulphone à la place d\'Android',
            style: TextStyle(fontSize: 22, fontWeight: FontWeight.bold),
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: 20),
          // Pré-vol en direct
          if (_checking) const LinearProgressIndicator(),
          if (s != null) ...[
            _CheckRow('Batterie ≥ 50 %', s.batteryOk, s.batteryPct >= 0 ? '${s.batteryPct} %' : 'inconnu'),
            _CheckRow('Stockage libre ≥ 8 Go', s.storageOk, '${(s.freeStorageBytes / 1024 / 1024 / 1024).toStringAsFixed(1)} Go'),
            _CheckRow('Appareil identifié', true, '${s.model} (Android ${s.androidVersion})'),
            const SizedBox(height: 12),
          ],
          FilledButton.icon(
            onPressed: _checking ? null : _onInstallPressed,
            icon: const Icon(Icons.download_for_offline),
            label: const Text('Installer Grulphone OS'),
          ),
          const SizedBox(height: 16),
          const Text(
            '⚠️ Le flash remplace Android : bootloader déverrouillé requis, '
            'toutes les données seront effacées. Un tap lance le pré-vol, '
            'puis la commande exacte prête à copier.',
            style: TextStyle(color: Colors.orange),
          ),
        ],
      ),
    );
  }
}

class _CheckRow extends StatelessWidget {
  final String label;
  final bool ok;
  final String detail;

  const _CheckRow(this.label, this.ok, this.detail);

  @override
  Widget build(BuildContext context) {
    return ListTile(
      contentPadding: EdgeInsets.zero,
      leading: Icon(ok ? Icons.check_circle : Icons.warning, color: ok ? Colors.green : Colors.orange),
      title: Text(label),
      trailing: Text(detail),
    );
  }
}
