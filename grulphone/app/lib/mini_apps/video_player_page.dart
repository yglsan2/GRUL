import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:video_player/video_player.dart';

/// Lecteur vidéo embarqué : choisit une vidéo de l'appareil et la lit.
/// Fallback quand aucun lecteur vidéo n'est installé.
class VideoPlayerPage extends StatefulWidget {
  const VideoPlayerPage({super.key});

  @override
  State<VideoPlayerPage> createState() => _VideoPlayerPageState();
}

class _VideoPlayerPageState extends State<VideoPlayerPage> {
  VideoPlayerController? _controller;
  String? _name;

  Future<void> _pickAndPlay() async {
    final result = await FilePicker.platform.pickFiles(type: FileType.video);
    if (result == null || result.files.single.path == null) {
      return;
    }
    await _controller?.dispose();
    final c = VideoPlayerController.file(File(result.files.single.path!));
    await c.initialize();
    c.play();
    if (mounted) {
      setState(() {
        _controller = c;
        _name = result.files.single.name;
      });
    }
  }

  @override
  void dispose() {
    _controller?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final c = _controller;
    return Scaffold(
      appBar: AppBar(title: Text(_name ?? 'Lecteur vidéo')),
      body: Column(
        children: [
          Expanded(
            child: c != null && c.value.isInitialized
                ? Center(
                    child: AspectRatio(
                      aspectRatio: c.value.aspectRatio,
                      child: VideoPlayer(c),
                    ),
                  )
                : const Center(child: Text('Aucune vidéo sélectionnée')),
          ),
          if (c != null && c.value.isInitialized)
            VideoProgressIndicator(c, allowScrubbing: true),
          Padding(
            padding: const EdgeInsets.all(12),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                IconButton(
                  iconSize: 40,
                  icon: Icon(c != null && c.value.isPlaying ? Icons.pause_circle : Icons.play_circle),
                  onPressed: c == null
                      ? null
                      : () => setState(() => c.value.isPlaying ? c.pause() : c.play()),
                ),
                const SizedBox(width: 12),
                FilledButton.icon(
                  onPressed: _pickAndPlay,
                  icon: const Icon(Icons.folder_open),
                  label: const Text('Choisir une vidéo'),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
