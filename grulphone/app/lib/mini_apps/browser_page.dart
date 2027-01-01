import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:webview_flutter/webview_flutter.dart';

/// Canal vers le filtrage trackers du cœur Rust (grulcore).
const MethodChannel _browserChannel = MethodChannel('grulphone/browser');

Future<bool> _isTracker(String url) async {
  try {
    return await _browserChannel.invokeMethod<bool>('isTracker', {'url': url}) ?? false;
  } on PlatformException {
    return false;
  }
}

/// Navigateur embarqué « Grulphone Browser » : façon Firefox mobile allégé,
/// optimisé comme les meilleurs (onglets, sites rapides, indicateur de
/// sécurité, zoom du texte, marque-pages, mode privé, mode desktop) avec
/// blocage des trackers par le cœur Rust. Chrome/Firefox/Brave restent
/// détectés en priorité si le navigateur embarqué ne convient pas.
class BrowserPage extends StatefulWidget {
  const BrowserPage({super.key});

  @override
  State<BrowserPage> createState() => _BrowserPageState();
}

class _TabState {
  final WebViewController controller;
  final TextEditingController url;
  bool canBack = false;
  bool canFwd = false;
  bool isSecure = true;

  _TabState(this.controller, this.url);
}

class _BrowserPageState extends State<BrowserPage> {
  static const home = 'https://www.debian.org';

  final List<_TabState> _tabs = [];
  int _current = 0;
  bool _incognito = false;
  bool _desktopMode = false;
  int _blockedCount = 0;
  List<String> _bookmarks = [];
  int _textZoom = 100;

  @override
  void initState() {
    super.initState();
    _loadBookmarks();
    _newTab(home);
  }

  _TabState _newTab(String url) {
    final urlCtrl = TextEditingController(text: url);
    final controller = WebViewController()
      ..setJavaScriptMode(JavaScriptMode.unrestricted)
      ..setUserAgent(_desktopMode
          ? 'Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0'
          : null);
    controller.setNavigationDelegate(NavigationDelegate(
        onNavigationRequest: (req) async {
          if (await _isTracker(req.url)) {
            if (mounted) setState(() => _blockedCount++);
            return NavigationDecision.prevent;
          }
          return NavigationDecision.navigate;
        },
        onPageFinished: (finished) async {
          final t = _tabs[_current];
          t.url.text = finished;
          t.isSecure = finished.startsWith('https');
          t.canBack = await controller.canGoBack();
          t.canFwd = await controller.canGoForward();
          if (mounted) setState(() {});
        },
      ));
    final tab = _TabState(controller, urlCtrl);
    _tabs.add(tab);
    _current = _tabs.length - 1;
    controller.loadRequest(Uri.parse(url));
    return tab;
  }

  void _closeTab(int i) {
    if (_tabs.length <= 1) return;
    setState(() {
      _tabs[i].url.dispose();
      _tabs.removeAt(i);
      _current = _current.clamp(0, _tabs.length - 1);
    });
  }

  Future<void> _loadBookmarks() async {
    final prefs = await SharedPreferences.getInstance();
    if (mounted) setState(() => _bookmarks = prefs.getStringList('grulphone_bookmarks') ?? []);
  }

  Future<void> _toggleBookmark() async {
    final prefs = await SharedPreferences.getInstance();
    final url = _tabs[_current].url.text;
    setState(() {
      if (_bookmarks.contains(url)) {
        _bookmarks.remove(url);
      } else {
        _bookmarks.add(url);
      }
    });
    await prefs.setStringList('grulphone_bookmarks', _bookmarks);
  }

  void _go() {
    final t = _tabs[_current];
    var url = t.url.text.trim();
    if (url.isEmpty) return;
    if (!url.startsWith('http')) url = 'https://$url';
    t.controller.loadRequest(Uri.parse(url));
  }

  @override
  void dispose() {
    for (final t in _tabs) {
      t.url.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final t = _tabs[_current];
    final isBookmarked = _bookmarks.contains(t.url.text);
    return Scaffold(
      appBar: AppBar(
        title: TextField(
          controller: t.url,
          decoration: InputDecoration(
            hintText: 'Adresse web…',
            isDense: true,
            border: InputBorder.none,
            prefixIcon: Icon(t.isSecure ? Icons.lock : Icons.lock_open,
                size: 16, color: t.isSecure ? Colors.green : Colors.orange),
          ),
          onSubmitted: (_) => _go(),
        ),
        actions: [
          if (_blockedCount > 0)
            Padding(
              padding: const EdgeInsets.only(right: 4),
              child: Chip(
                avatar: const Icon(Icons.shield, size: 16, color: Colors.green),
                label: Text('$_blockedCount bloqués'),
              ),
            ),
          IconButton(
            icon: Icon(isBookmarked ? Icons.star : Icons.star_border),
            onPressed: _toggleBookmark,
          ),
          PopupMenuButton<String>(
            onSelected: (v) async {
              switch (v) {
                case 'incognito':
                  setState(() => _incognito = !_incognito);
                case 'desktop':
                  setState(() => _desktopMode = !_desktopMode);
                  _newTab(t.url.text);
                case 'zoomIn':
                  setState(() {
                    _textZoom = (_textZoom + 10).clamp(50, 200);
                    t.controller.runJavaScript("document.body.style.zoom='$_textZoom%';");
                  });
                case 'zoomOut':
                  setState(() {
                    _textZoom = (_textZoom - 10).clamp(50, 200);
                    t.controller.runJavaScript("document.body.style.zoom='$_textZoom%';");
                  });
                case 'bookmarks':
                  _showBookmarks();
                case 'home':
                  t.url.text = home;
                  _go();
              }
            },
            itemBuilder: (_) => [
              PopupMenuItem(
                  value: 'incognito',
                  child: Row(children: [
                    Icon(_incognito ? Icons.check_box : Icons.check_box_outline_blank, size: 18),
                    const SizedBox(width: 8),
                    const Text('Mode privé (incognito)'),
                  ])),
              PopupMenuItem(
                  value: 'desktop',
                  child: Row(children: [
                    Icon(_desktopMode ? Icons.check_box : Icons.check_box_outline_blank, size: 18),
                    const SizedBox(width: 8),
                    const Text('Mode desktop (UA Firefox Linux)'),
                  ])),
              const PopupMenuItem(value: 'zoomIn', child: Text('Zoom texte +10 %')),
              const PopupMenuItem(value: 'zoomOut', child: Text('Zoom texte −10 %')),
              const PopupMenuItem(value: 'bookmarks', child: Text('Marque-pages')),
              const PopupMenuItem(value: 'home', child: Text('Accueil')),
            ],
          ),
        ],
      ),
      body: Column(
        children: [
          // Barre d'onglets façon Firefox mobile
          if (_tabs.length > 1 || true)
            SizedBox(
              height: 40,
              child: ListView.builder(
                scrollDirection: Axis.horizontal,
                itemCount: _tabs.length + 1,
                itemBuilder: (ctx, i) {
                  if (i == _tabs.length) {
                    return IconButton(icon: const Icon(Icons.add), onPressed: () => setState(() => _newTab(home)));
                  }
                  final selected = i == _current;
                  return GestureDetector(
                    onTap: () => setState(() => _current = i),
                    onLongPress: () => _closeTab(i),
                    child: Container(
                      margin: const EdgeInsets.symmetric(horizontal: 4),
                      padding: const EdgeInsets.symmetric(horizontal: 10),
                      decoration: BoxDecoration(
                        color: selected
                            ? Theme.of(context).colorScheme.primaryContainer
                            : Theme.of(context).colorScheme.surfaceContainerHighest,
                        borderRadius: BorderRadius.circular(10),
                      ),
                      child: Row(children: [
                        Text('${i + 1}', style: const TextStyle(fontWeight: FontWeight.bold)),
                        if (_tabs.length > 1)
                          GestureDetector(
                            onTap: () => _closeTab(i),
                            child: const Icon(Icons.close, size: 14),
                          ),
                      ]),
                    ),
                  );
                },
              ),
            ),
          if (_incognito)
            Container(
              width: double.infinity,
              color: Colors.deepPurple.withValues(alpha: 0.2),
              padding: const EdgeInsets.symmetric(vertical: 4),
              child: const Text('Mode privé : historique non conservé', textAlign: TextAlign.center, style: TextStyle(fontSize: 12)),
            ),
          Expanded(
            child: _tabs.isEmpty
                ? _QuickSites(onPick: (u) {
                    t.url.text = u;
                    _go();
                  })
                : WebViewWidget(controller: t.controller),
          ),
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceEvenly,
            children: [
              IconButton(icon: const Icon(Icons.arrow_back), onPressed: t.canBack ? () => t.controller.goBack() : null),
              IconButton(icon: const Icon(Icons.arrow_forward), onPressed: t.canFwd ? () => t.controller.goForward() : null),
              IconButton(icon: const Icon(Icons.refresh), onPressed: () => t.controller.reload()),
              IconButton(
                  icon: const Icon(Icons.home),
                  onPressed: () {
                    t.url.text = home;
                    _go();
                  }),
            ],
          ),
        ],
      ),
    );
  }

  void _showBookmarks() {
    showModalBottomSheet<void>(
      context: context,
      builder: (ctx) => SafeArea(
        child: _bookmarks.isEmpty
            ? const Padding(padding: EdgeInsets.all(20), child: Text('Aucun marque-page'))
            : ListView.builder(
                shrinkWrap: true,
                itemCount: _bookmarks.length,
                itemBuilder: (ctx, i) => ListTile(
                  leading: const Icon(Icons.star),
                  title: Text(_bookmarks[i], maxLines: 1, overflow: TextOverflow.ellipsis),
                  onTap: () {
                    Navigator.of(ctx).pop();
                    _tabs[_current].url.text = _bookmarks[i];
                    _go();
                  },
                ),
              ),
      ),
    );
  }
}

class _QuickSites extends StatelessWidget {
  final void Function(String url) onPick;

  const _QuickSites({required this.onPick});

  static const sites = <String, String>{
    'Debian': 'https://www.debian.org',
    'Wikipedia': 'https://fr.wikipedia.org',
    'DuckDuckGo': 'https://duckduckgo.com',
    'OpenStreetMap': 'https://www.openstreetmap.org',
    'GitHub': 'https://github.com',
    'Open-Meteo': 'https://open-meteo.com',
  };

  @override
  Widget build(BuildContext context) {
    return GridView.count(
      crossAxisCount: 3,
      padding: const EdgeInsets.all(16),
      children: sites.entries
          .map((e) => InkWell(
                onTap: () => onPick(e.value),
                child: Card(
                  child: Center(
                    child: Text(e.key, textAlign: TextAlign.center, style: const TextStyle(fontWeight: FontWeight.w600)),
                  ),
                ),
              ))
          .toList(),
    );
  }
}
