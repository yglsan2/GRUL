import 'dart:convert';

import 'package:flutter/services.dart';

/// Modèle d'une app installée sur le téléphone.
class InstalledApp {
  final String package;
  final String label;

  const InstalledApp({required this.package, required this.label});

  factory InstalledApp.fromJson(Map<String, dynamic> json) => InstalledApp(
        package: json['package'] as String,
        label: json['label'] as String,
      );
}

/// Canal natif "grulphone/apps" : lister et lancer les apps Android existantes,
/// comme le ferait un lanceur système (équivalent mobile d'un `apt list --installed`).
class AppsChannel {
  static const MethodChannel _channel = MethodChannel('grulphone/apps');

  static Future<List<InstalledApp>> listApps() async {
    try {
      final raw = await _channel.invokeMethod<String>('listApps');
      if (raw == null) return [];
      final decoded = jsonDecode(raw);
      if (decoded is! List) return [];
      return decoded
          .whereType<Map<String, dynamic>>()
          .map(InstalledApp.fromJson)
          .toList();
    } on PlatformException {
      return [];
    } on FormatException {
      return [];
    }
  }

  static Future<bool> launchApp(String package) async {
    try {
      final ok = await _channel.invokeMethod<bool>('launchApp', {'package': package});
      return ok ?? false;
    } on PlatformException {
      return false;
    }
  }
}
