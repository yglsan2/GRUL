import 'dart:convert';

import 'package:flutter/services.dart';

/// Statut appareil pour le pré-vol de l'installation de Grulphone OS.
class DeviceStatus {
  final int batteryPct; // -1 si inconnu
  final int freeStorageBytes;
  final String androidVersion;
  final String model;

  const DeviceStatus({
    required this.batteryPct,
    required this.freeStorageBytes,
    required this.androidVersion,
    required this.model,
  });

  factory DeviceStatus.fromJson(Map<String, dynamic> json) => DeviceStatus(
        batteryPct: (json['batteryPct'] as num?)?.toInt() ?? -1,
        freeStorageBytes: (json['freeStorageBytes'] as num?)?.toInt() ?? 0,
        androidVersion: json['androidVersion'] as String? ?? '?',
        model: json['model'] as String? ?? '?',
      );

  bool get batteryOk => batteryPct < 0 || batteryPct >= 50;
  bool get storageOk => freeStorageBytes >= 8 * 1024 * 1024 * 1024; // image ~4-8 Go
}

/// Canal natif : statut appareil + préparation de l'installation.
class OsInstallChannel {
  static const MethodChannel _channel = MethodChannel('grulphone/security');

  static Future<DeviceStatus> deviceStatus() async {
    try {
      final raw = await _channel.invokeMethod<String>('deviceStatus');
      if (raw == null) {
        return const DeviceStatus(batteryPct: -1, freeStorageBytes: 0, androidVersion: '?', model: '?');
      }
      final decoded = jsonDecode(raw);
      return decoded is Map<String, dynamic> ? DeviceStatus.fromJson(decoded) : const DeviceStatus(batteryPct: -1, freeStorageBytes: 0, androidVersion: '?', model: '?');
    } on PlatformException {
      return const DeviceStatus(batteryPct: -1, freeStorageBytes: 0, androidVersion: '?', model: '?');
    } on FormatException {
      return const DeviceStatus(batteryPct: -1, freeStorageBytes: 0, androidVersion: '?', model: '?');
    }
  }
}
