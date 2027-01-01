import 'dart:convert';

import 'package:flutter/services.dart';

/// Entrée d'audit : une app et ses permissions demandées.
class PermissionAuditEntry {
  final String package;
  final List<String> permissions;
  final int score; // 0..100, calculé par le cœur Rust quand disponible
  final int permissionCount;

  const PermissionAuditEntry({
    required this.package,
    required this.permissions,
    required this.score,
    required this.permissionCount,
  });

  factory PermissionAuditEntry.fromJson(Map<String, dynamic> json) {
    final perms = json['permissions'];
    return PermissionAuditEntry(
      package: json['package'] as String? ?? '',
      permissions: perms is List ? perms.map((e) => e.toString()).toList() : const [],
      score: (json['score'] as num?)?.toInt() ?? 0,
      permissionCount: (json['permissionCount'] as num?)?.toInt() ?? 0,
    );
  }
}

/// Canal natif "grulphone/security" : audit des permissions, pare-feu par app.
class SecurityChannel {
  static const MethodChannel _channel = MethodChannel('grulphone/security');
  static const MethodChannel _core = MethodChannel('grulphone/core');

  /// Audit brut des permissions de toutes les apps (Kotlin).
  static Future<List<PermissionAuditEntry>> auditPermissions() async {
    try {
      final raw = await _channel.invokeMethod<String>('auditPermissions');
      if (raw == null) return [];
      final decoded = jsonDecode(raw);
      if (decoded is! List) return [];
      final entries = decoded
          .whereType<Map<String, dynamic>>()
          .map(PermissionAuditEntry.fromJson)
          .toList();
      // Score de risque calculé par le cœur Rust (rapide, natif)
      try {
        final scored = await _core.invokeMethod<String>(
          'scorePermissions',
          {'appsJson': raw},
        );
        if (scored != null) {
          final list = jsonDecode(scored);
          if (list is List) {
            return list
                .whereType<Map<String, dynamic>>()
                .map(PermissionAuditEntry.fromJson)
                .toList();
          }
        }
      } on PlatformException {
        // fallback : scores Kotlin déjà présents dans auditPermissions
      }
      return entries;
    } on PlatformException {
      return [];
    } on FormatException {
      return [];
    }
  }

  static Future<bool> requestVpn() async {
    try {
      return await _channel.invokeMethod<bool>('requestVpn') ?? false;
    } on PlatformException {
      return false;
    }
  }

  static Future<void> setFirewall({required bool enable, required List<String> blockedPackages}) async {
    try {
      await _channel.invokeMethod('setFirewall', {
        'enable': enable,
        'blockedPackages': blockedPackages,
      });
    } on PlatformException {
      // le pare-feu reste désactivé, l'app continue de fonctionner
    }
  }

  static Future<bool> firewallActive() async {
    try {
      return await _channel.invokeMethod<bool>('firewallActive') ?? false;
    } on PlatformException {
      return false;
    }
  }

  static Future<List<String>> blockedPackages() async {
    try {
      final raw = await _channel.invokeMethod<List<dynamic>>('blockedPackages');
      return raw?.map((e) => e.toString()).toList() ?? [];
    } on PlatformException {
      return [];
    }
  }

  /// Infos sur le moteur natif (Rust ou fallback Kotlin).
  static Future<Map<String, dynamic>> engineInfo() async {
    try {
      final raw = await _core.invokeMethod<String>('engineInfo');
      if (raw == null) return {'native': false, 'engine': 'unknown'};
      final decoded = jsonDecode(raw);
      return decoded is Map<String, dynamic> ? decoded : {'native': false};
    } on PlatformException {
      return {'native': false, 'engine': 'unavailable'};
    } on FormatException {
      return {'native': false, 'engine': 'unavailable'};
    }
  }
}
