import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:path_provider/path_provider.dart';
import 'package:permission_handler/permission_handler.dart';
import 'package:record/record.dart';

/// Magnétophone embarqué (fallback quand aucune app d'enregistrement n'est installée).
class RecorderPage extends StatefulWidget {
  const RecorderPage({super.key});

  @override
  State<RecorderPage> createState() => _RecorderPageState();
}

class _RecorderPageState extends State<RecorderPage> {
  final AudioRecorder _recorder = AudioRecorder();
  bool _recording = false;
  String? _lastFile;
  Timer? _timer;
  int _seconds = 0;

  Future<void> _toggle() async {
    if (_recording) {
      final path = await _recorder.stop();
      _timer?.cancel();
      setState(() {
        _recording = false;
        _lastFile = path;
        _seconds = 0;
      });
      return;
    }
    final granted = await Permission.microphone.request().isGranted;
    if (!granted) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Permission micro refusée')));
      }
      return;
    }
    final dir = await getApplicationDocumentsDirectory();
    final path = '${dir.path}/enregistrement_${DateTime.now().millisecondsSinceEpoch}.m4a';
    await _recorder.start(const RecordConfig(), path: path);
    _timer = Timer.periodic(const Duration(seconds: 1), (_) {
      if (mounted) setState(() => _seconds++);
    });
    setState(() => _recording = true);
  }

  @override
  void dispose() {
    _timer?.cancel();
    _recorder.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Magnétophone')),
      body: Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(_recording ? Icons.stop_circle : Icons.mic, size: 90,
                color: _recording ? Colors.red : Theme.of(context).colorScheme.primary),
            const SizedBox(height: 16),
            Text('${(_seconds ~/ 60).toString().padLeft(2, '0')}:${(_seconds % 60).toString().padLeft(2, '0')}',
                style: const TextStyle(fontSize: 32)),
            const SizedBox(height: 24),
            FilledButton.icon(
              onPressed: _toggle,
              icon: Icon(_recording ? Icons.stop : Icons.fiber_manual_record),
              label: Text(_recording ? 'Arrêter' : 'Enregistrer'),
            ),
            if (_lastFile != null) ...[
              const SizedBox(height: 16),
              Text('Dernier fichier :\n${File(_lastFile!).uri.pathSegments.last}',
                  textAlign: TextAlign.center, style: const TextStyle(fontSize: 12)),
            ],
          ],
        ),
      ),
    );
  }
}
