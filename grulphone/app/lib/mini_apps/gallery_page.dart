import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:intl/intl.dart';
import 'package:photo_manager/photo_manager.dart';

/// Galerie embarquée, pensée pour être aussi fluide que Google Photos /
/// Apple Photos tout en restant légère :
/// - scroll infini paginé (charge par pages de 60, tri date décroissante) ;
/// - miniatures avec cacheWidth borné (limite la RAM) + gaplessPlayback ;
/// - photos ET vidéos (badge ▶) ;
/// - plein écran avec Hero + zoom (InteractiveViewer).
class GalleryPage extends StatefulWidget {
  const GalleryPage({super.key});

  @override
  State<GalleryPage> createState() => _GalleryPageState();
}

class _GalleryPageState extends State<GalleryPage> {
  static const _pageSize = 60;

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
      onlyAll: true,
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
    _album = albums.first;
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

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: Text('Galerie (${_items.length})')),
      body: _loading
          ? const Center(child: CircularProgressIndicator())
          : _items.isEmpty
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
                    final a = _items[i];
                    return _Thumb(asset: a);
                  },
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
      child: Stack(
        fit: StackFit.expand,
        children: [
          FutureBuilder<Uint8List?>(
            future: asset.thumbnailDataWithSize(const ThumbnailSize(300, 300)),
            builder: (context, snap) {
              if (snap.data == null) {
                return Container(color: Theme.of(context).colorScheme.surfaceContainerHighest);
              }
              // cacheWidth borné : la galerie reste légère en RAM
              return Image.memory(
                snap.data!,
                fit: BoxFit.cover,
                cacheWidth: 300,
                gaplessPlayback: true,
              );
            },
          ),
          if (asset.type == AssetType.video)
            const Center(child: Icon(Icons.play_circle_fill, color: Colors.white, size: 36)),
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
    );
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
        child: FutureBuilder<Uint8List?>(
          future: asset.thumbnailDataWithSize(const ThumbnailSize(1440, 1440)),
          builder: (context, snap) {
            if (snap.connectionState == ConnectionState.waiting) {
              return const CircularProgressIndicator();
            }
            if (snap.data == null) return const Text('Aperçu indisponible');
            return InteractiveViewer(
              minScale: 0.5,
              maxScale: 4,
              child: Image.memory(snap.data!, fit: BoxFit.contain, cacheWidth: 1440),
            );
          },
        ),
      ),
    );
  }
}
