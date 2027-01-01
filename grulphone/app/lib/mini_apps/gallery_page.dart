import 'package:flutter/material.dart';
import 'package:intl/intl.dart';
import 'package:photo_manager/photo_manager.dart';
import 'package:photo_manager_image_provider/photo_manager_image_provider.dart';

/// Galerie embarquée, optimisée façon Google Photos / Apple Photos :
/// - provider d'images natif (photo_manager_image_provider) : décodage matériel
///   + cache mémoire géré par le framework, bien plus rapide que Image.memory ;
/// - scroll infini paginé (60/page), tri date décroissante ;
/// - sélecteur d'albums + pull-to-refresh ;
/// - photos ET vidéos (badge ▶ + durée) ;
/// - plein écran avec Hero + zoom (InteractiveViewer) ;
/// - libération du cache à la fermeture.
class GalleryPage extends StatefulWidget {
  const GalleryPage({super.key});

  @override
  State<GalleryPage> createState() => _GalleryPageState();
}

class _GalleryPageState extends State<GalleryPage> {
  static const _pageSize = 60;

  List<AssetPathEntity> _albums = [];
  AssetPathEntity? _album;
  final List<AssetEntity> _items = [];
  bool _loading = true;
  bool _loadingMore = false;
  bool _hasMore = true;
  final _scroll = ScrollController();

  @override
  void initState() {
    super.initState();
    _scroll.addListener(_onScroll);
    _load();
  }

  @override
  void dispose() {
    _scroll.dispose();
    PhotoManager.clearFileCache(); // libère le cache à la fermeture
    super.dispose();
  }

  void _onScroll() {
    if (_scroll.position.pixels > _scroll.position.maxScrollExtent - 800) {
      _loadMore();
    }
  }

  Future<void> _load() async {
    final perm = await PhotoManager.requestPermissionExtend();
    if (!perm.isAuth) {
      if (mounted) {
        setState(() => _loading = false);
      }
      return;
    }
    final albums = await PhotoManager.getAssetPathList(
      type: RequestType.common, // photos + vidéos
      onlyAll: false,
      filterOption: FilterOptionGroup(
        orders: const [OrderOption(type: OrderOptionType.createDate, asc: false)],
      ),
    );
    if (albums.isEmpty) {
      if (mounted) {
        setState(() => _loading = false);
      }
      return;
    }
    _albums = albums;
    _album = albums.firstWhere((a) => a.isAll, orElse: () => albums.first);
    await _loadMore(first: true);
  }

  Future<void> _loadMore({bool first = false}) async {
    final album = _album;
    if (album == null || _loadingMore || !_hasMore) return;
    setState(() => _loadingMore = true);
    final page = first ? 0 : _items.length ~/ _pageSize;
    final assets = await album.getAssetListPaged(page: page, size: _pageSize);
    if (mounted) {
      setState(() {
        if (first) {
          _items
            ..clear()
            ..addAll(assets);
        } else {
          _items.addAll(assets);
        }
        _hasMore = assets.length == _pageSize;
        _loading = false;
        _loadingMore = false;
      });
    }
  }

  Future<void> _switchAlbum(AssetPathEntity album) async {
    setState(() {
      _album = album;
      _loading = true;
      _hasMore = true;
    });
    await _loadMore(first: true);
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Text('Galerie (${_items.length})'),
        actions: [
          if (_albums.length > 1)
            PopupMenuButton<AssetPathEntity>(
              icon: const Icon(Icons.photo_album),
              onSelected: _switchAlbum,
              itemBuilder: (_) => _albums
                  .map((a) => PopupMenuItem(value: a, child: Text(a.name)))
                  .toList(),
            ),
        ],
      ),
      body: _loading
          ? const Center(child: CircularProgressIndicator())
          : RefreshIndicator(
              onRefresh: () async {
                setState(() => _hasMore = true);
                await _loadMore(first: true);
              },
              child: _items.isEmpty
                  ? const Center(child: Text('Aucune photo ni vidéo trouvée'))
                  : GridView.builder(
                      controller: _scroll,
                      padding: const EdgeInsets.all(3),
                      gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                        crossAxisCount: 3,
                        mainAxisSpacing: 3,
                        crossAxisSpacing: 3,
                      ),
                      itemCount: _items.length + (_hasMore ? 1 : 0),
                      itemBuilder: (context, i) {
                        if (i == _items.length) {
                          return const Center(child: CircularProgressIndicator());
                        }
                        return _Thumb(asset: _items[i]);
                      },
                    ),
            ),
    );
  }
}

class _Thumb extends StatelessWidget {
  final AssetEntity asset;

  const _Thumb({required this.asset});

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () => Navigator.of(context).push(MaterialPageRoute(
        builder: (_) => _FullPage(asset: asset),
      )),
      child: Hero(
        tag: asset.id,
        child: Stack(
          fit: StackFit.expand,
          children: [
            Image(
              image: AssetEntityImageProvider(asset, thumbnailSize: const ThumbnailSize(300, 300), isOriginal: false),
              fit: BoxFit.cover,
              frameBuilder: (context, child, frame, wasSync) => wasSync
                  ? child
                  : AnimatedOpacity(opacity: frame == null ? 0 : 1, duration: const Duration(milliseconds: 150), child: child),
            ),
            if (asset.type == AssetType.video) ...[
              const Center(child: Icon(Icons.play_circle_fill, color: Colors.white, size: 36)),
              Positioned(
                right: 4,
                bottom: 4,
                child: Text(
                  _fmtDuration(asset.duration),
                  style: const TextStyle(color: Colors.white, fontSize: 10, shadows: [Shadow(blurRadius: 2)]),
                ),
              ),
            ],
            Positioned(
              left: 4,
              bottom: 2,
              child: Text(
                DateFormat('dd/MM/yyyy').format(asset.createDateTime),
                style: const TextStyle(color: Colors.white, fontSize: 9, shadows: [Shadow(blurRadius: 2)]),
              ),
            ),
          ],
        ),
      ),
    );
  }

  static String _fmtDuration(int seconds) {
    final m = seconds ~/ 60;
    final s = seconds % 60;
    return '$m:${s.toString().padLeft(2, '0')}';
  }
}

class _FullPage extends StatelessWidget {
  final AssetEntity asset;

  const _FullPage({required this.asset});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: Text(DateFormat('dd/MM/yyyy HH:mm').format(asset.createDateTime))),
      body: Center(
        child: Hero(
          tag: asset.id,
          child: InteractiveViewer(
            minScale: 0.5,
            maxScale: 4,
            child: Image(
              image: AssetEntityImageProvider(asset, thumbnailSize: const ThumbnailSize(1440, 1440), isOriginal: false),
              fit: BoxFit.contain,
            ),
          ),
        ),
      ),
    );
  }
}
