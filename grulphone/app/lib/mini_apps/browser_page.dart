import 'package:flutter/material.dart';
import 'package:webview_flutter/webview_flutter.dart';

/// Navigateur embarqué (WebView) — fallback quand aucun navigateur n'est installé.
class BrowserPage extends StatefulWidget {
  const BrowserPage({super.key});

  @override
  State<BrowserPage> createState() => _BrowserPageState();
}

class _BrowserPageState extends State<BrowserPage> {
  late final WebViewController _controller;
  final _urlController = TextEditingController(text: 'https://www.debian.org');

  @override
  void initState() {
    super.initState();
    _controller = WebViewController()
      ..setJavaScriptMode(JavaScriptMode.unrestricted)
      ..loadRequest(Uri.parse(_urlController.text));
  }

  void _go() {
    var url = _urlController.text.trim();
    if (url.isEmpty) return;
    if (!url.startsWith('http')) url = 'https://$url';
    _controller.loadRequest(Uri.parse(url));
  }

  @override
  void dispose() {
    _urlController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: TextField(
          controller: _urlController,
          decoration: const InputDecoration(hintText: 'Adresse web…', isDense: true, border: InputBorder.none),
          onSubmitted: (_) => _go(),
        ),
        actions: [IconButton(icon: const Icon(Icons.refresh), onPressed: _go)],
      ),
      body: WebViewWidget(controller: _controller),
    );
  }
}
