import 'package:flutter/material.dart';

import 'services/apps_channel.dart';

/// Apps du projet embarquées en source dans `vendor/` (sous-modules, façon Mobian :
/// on réutilise les paquets existants plutôt que de réinventer).
const kdenzaPackage = 'com.example.agenda_libre';
const radioPackage = 'com.melophile.smart_wake_radio';

/// Ouvre une app embarquée du projet si elle est installée sur le téléphone,
/// sinon affiche une explication avec le dépôt source (code embarqué dans vendor/).
Future<void> openProjectApp(
  BuildContext context, {
  required String package,
  required String name,
  required String repo,
}) async {
  final ok = await AppsChannel.launchApp(package);
  if (ok || !context.mounted) return;
  await showDialog<void>(
    context: context,
    builder: (ctx) => AlertDialog(
      title: Text('$name non installé'),
      content: Text(
        'Le code source de $name est embarqué dans ce dépôt (vendor/), '
        'façon Mobian. Installez son APK depuis $repo pour l\'ouvrir depuis Grulphone.',
      ),
      actions: [
        TextButton(onPressed: () => Navigator.of(ctx).pop(), child: const Text('OK')),
      ],
    ),
  );
}

/// Tuile Agenda — Kdenza (agenda / liste de courses).
Future<void> openAgenda(BuildContext context) => openProjectApp(
      context,
      package: kdenzaPackage,
      name: 'Kdenza (agenda)',
      repo: 'https://github.com/yglsan2/Kdenza',
    );

/// Tuile Radio-réveil — RadioR-veil.
Future<void> openRadioReveil(BuildContext context) => openProjectApp(
      context,
      package: radioPackage,
      name: 'RadioR-veil (radio-réveil)',
      repo: 'https://github.com/yglsan2/RadioR-veil',
    );
