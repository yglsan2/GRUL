import 'package:flutter/material.dart';
import 'package:share_plus/share_plus.dart';

/// Partage embarqué (fallback système) : partage de texte/lien via la feuille Android.
class SharePage extends StatefulWidget {
  const SharePage({super.key});

  @override
  State<SharePage> createState() => _SharePageState();
}

class _SharePageState extends State<SharePage> {
  final _controller = TextEditingController();

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Partager')),
      body: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            TextField(
              controller: _controller,
              maxLines: 5,
              decoration: const InputDecoration(
                labelText: 'Texte ou lien à partager',
                border: OutlineInputBorder(),
              ),
            ),
            const SizedBox(height: 16),
            FilledButton.icon(
              onPressed: () {
                final text = _controller.text.trim();
                if (text.isEmpty) return;
                SharePlus.instance.share(ShareParams(text: text));
              },
              icon: const Icon(Icons.share),
              label: const Text('Partager…'),
            ),
          ],
        ),
      ),
    );
  }
}
