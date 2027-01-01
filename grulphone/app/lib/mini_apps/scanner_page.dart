import 'package:flutter/material.dart';
import 'package:mobile_scanner/mobile_scanner.dart';
import 'package:url_launcher/url_launcher.dart';

/// Scanner embarqué (QR / codes-barres) — fallback quand aucun scanner n'est installé.
class ScannerPage extends StatelessWidget {
  const ScannerPage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Scanner')),
      body: Stack(
        children: [
          MobileScanner(
            onDetect: (capture) async {
              final code = capture.barcodes.isNotEmpty ? capture.barcodes.first.rawValue : null;
              if (code == null || !context.mounted) return;
              Navigator.of(context).push(MaterialPageRoute(
                builder: (_) => _ScanResultPage(code: code),
              ));
            },
          ),
          Center(
            child: Container(
              width: 240,
              height: 240,
              decoration: BoxDecoration(
                border: Border.all(color: Colors.white70, width: 3),
                borderRadius: BorderRadius.circular(16),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _ScanResultPage extends StatelessWidget {
  final String code;

  const _ScanResultPage({required this.code});

  @override
  Widget build(BuildContext context) {
    final isUrl = code.startsWith('http://') || code.startsWith('https://');
    return Scaffold(
      appBar: AppBar(title: const Text('Résultat du scan')),
      body: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            SelectableText(code, style: const TextStyle(fontSize: 16)),
            const SizedBox(height: 20),
            if (isUrl)
              FilledButton.icon(
                onPressed: () => launchUrl(Uri.parse(code), mode: LaunchMode.externalApplication),
                icon: const Icon(Icons.open_in_browser),
                label: const Text('Ouvrir le lien'),
              ),
          ],
        ),
      ),
    );
  }
}
