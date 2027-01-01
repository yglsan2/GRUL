import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';

/// Page « Installer Grulphone OS à la place d'Android ».
///
/// Honnêteté : une app Android ne peut PAS désinstaller Android elle-même
/// (partition system protégée, bootloader verrouillé). Le remplacement se fait
/// au moment du flash (fastboot). Cette page guide l'utilisateur pas à pas,
/// avec une checklist de pré-vol, comme demandé.
class OsInstallPage extends StatelessWidget {
  const OsInstallPage({super.key});

  static const _docUrl =
      'https://github.com/yglsan2/GRUL/tree/main/grulphone/os#installation-sur-appareil';

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Installer Grulphone OS')),
      body: ListView(
        padding: const EdgeInsets.all(20),
        children: [
          const Icon(Icons.system_update_alt, size: 64),
          const SizedBox(height: 12),
          const Text(
            'Installer Grulphone à la place d\'Android ?',
            style: TextStyle(fontSize: 22, fontWeight: FontWeight.bold),
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: 16),
          FilledButton.icon(
            onPressed: () => _confirmReplace(context),
            icon: const Icon(Icons.download_for_offline),
            label: const Text('Oui, installer Grulphone OS à la place d\'Android'),
          ),
          const SizedBox(height: 8),
          OutlinedButton.icon(
            onPressed: () => launchUrl(Uri.parse(_docUrl), mode: LaunchMode.externalApplication),
            icon: const Icon(Icons.menu_book),
            label: const Text('Voir la procédure complète'),
          ),
          const SizedBox(height: 20),
          const Text(
            '⚠️ Important : Android ne peut pas être « désinstallé » depuis une app — '
            'la partition système est protégée. Le remplacement se fait au flash, '
            'bootloader déverrouillé, et EFFACE TOUTES LES DONNÉES de l\'appareil.',
            style: TextStyle(color: Colors.orange),
          ),
        ],
      ),
    );
  }

  Future<void> _confirmReplace(BuildContext context) async {
    final yes = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Désinstaller Android ?'),
        content: const Text(
          'Voulez-vous désinstaller Android et mettre Grulphone OS à la place ?\n\n'
          'Cela effacera définitivement Android ET toutes les données de l\'appareil. '
          'Pensez à sauvegarder photos, contacts et comptes avant.',
        ),
        actions: [
          TextButton(onPressed: () => Navigator.of(ctx).pop(false), child: const Text('Annuler')),
          FilledButton(onPressed: () => Navigator.of(ctx).pop(true), child: const Text('Oui, remplacer')),
        ],
      ),
    );
    if (yes != true || !context.mounted) return;
    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Procédure d\'installation'),
        content: const SingleChildScrollView(
          child: Text(
            '1. Sauvegardez vos données (photos, contacts, comptes).\n'
            '2. Sur PC : déverrouillez le bootloader (OEM unlock + fastboot flashing unlock).\n'
            '3. Téléchargez l\'image Grulphone OS (grulphone-os.img) depuis le dépôt GRUL.\n'
            '4. Éteignez le téléphone, branchez-le en USB.\n'
            '5. Depuis le PC : fastboot flash grulphone grulphone-os.img\n'
            '   (ou lancez os/image/install-grulphone.sh depuis un Linux live).\n'
            '6. Redémarrez : Grulphone OS démarre à la place d\'Android.\n\n'
            'Checklist pré-vol : batterie > 50 %, câble USB fiable, bootloader déverrouillé, image téléchargée et vérifiée (sha1).',
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => launchUrl(Uri.parse(_docUrl), mode: LaunchMode.externalApplication),
            child: const Text('Ouvrir la doc complète'),
          ),
          FilledButton(onPressed: () => Navigator.of(ctx).pop(), child: const Text('Compris')),
        ],
      ),
    );
  }
}
