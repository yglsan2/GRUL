import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';

import 'mini_apps/browser_page.dart';
import 'mini_apps/calculator_page.dart';
import 'mini_apps/gallery_page.dart';
import 'mini_apps/recorder_page.dart';
import 'mini_apps/scanner_page.dart';
import 'mini_apps/share_page.dart';
import 'mini_apps/video_player_page.dart';
import 'mini_apps/weather_page.dart';
import 'services/apps_channel.dart';

/// Une fonction essentielle d'un OS mobile, avec les apps capables de la remplir.
class SystemFunction {
  final String id;
  final String label;
  final IconData icon;
  final Color color;
  final List<String> candidatePackages; // packages connus, testés dans l'ordre
  final String? repoHint; // dépôt du projet embarqué si app du projet
  final Widget? fallback; // mini-app embarquée si rien n'est installé

  const SystemFunction({
    required this.id,
    required this.label,
    required this.icon,
    required this.color,
    this.candidatePackages = const [],
    this.repoHint,
    this.fallback,
  });
}

/// Catalogue complet des fonctions d'un OS Android-like.
/// Chaque entrée : on tente de lancer une app installée connue ;
/// sinon on ouvre la mini-app embarquée (fallback) quand elle existe.
class SystemApps {
  static const functions = <SystemFunction>[
    SystemFunction(
      id: 'phone',
      label: 'Téléphone',
      icon: Icons.phone,
      color: Colors.green,
      candidatePackages: [
        'com.google.android.dialer', // Google Téléphone
        'com.android.dialer',
        'com.samsung.android.dialer',
        'com.miui.dialer',
      ],
    ),
    SystemFunction(
      id: 'contacts',
      label: 'Contacts',
      icon: Icons.contacts,
      color: Colors.blue,
      candidatePackages: [
        'com.google.android.contacts',
        'com.android.contacts',
        'com.samsung.android.app.contacts',
      ],
    ),
    SystemFunction(
      id: 'messages',
      label: 'Messages',
      icon: Icons.chat_bubble,
      color: Colors.lightBlue,
      candidatePackages: [
        'com.google.android.apps.messaging', // Google Messages (compatible SMS/MMS)
        'com.android.messaging',
        'com.samsung.android.messaging',
      ],
    ),
    SystemFunction(
      id: 'clock',
      label: 'Horloge / réveil',
      icon: Icons.alarm,
      color: Colors.deepOrange,
      candidatePackages: [
        'com.google.android.deskclock',
        'com.android.deskclock',
        'com.melophile.smart_wake_radio', // Alarm embarqué
      ],
    ),
    SystemFunction(
      id: 'camera',
      label: 'Photos / vidéos',
      icon: Icons.photo_camera,
      color: Colors.purple,
      candidatePackages: [
        'com.google.android.GoogleCamera',
        'com.android.camera2',
        'com.sec.android.app.camera',
        'com.google.android.apps.photos', // Galerie Google Photos
        'com.simplemobiletools.gallery.pro',
      ],
    ),
    SystemFunction(
      id: 'gallery',
      label: 'Galerie',
      icon: Icons.photo_library,
      color: Colors.purpleAccent,
      candidatePackages: [
        'com.google.android.apps.photos',
        'com.simplemobiletools.gallery.pro',
        'com.sec.android.gallery3d',
      ],
      fallback: GalleryPage(),
    ),
    SystemFunction(
      id: 'video',
      label: 'Vidéos',
      icon: Icons.play_circle,
      color: Colors.redAccent,
      // VLC en priorité : lecteur libre, très performant et couvre quasiment tous les formats.
      // Fallback embarqué : Media3 (ExoPlayer) via video_player — léger, mp4/mkv/webm/…
      candidatePackages: [
        'org.videolan.vlc',
        'org.mpris.cmcc' /* Celluloid (GNOME Videos) */,
        'com.mxtech.videoplayer.pro',
        'com.google.android.apps.youtube',
        'com.android.camera2',
      ],
      fallback: VideoPlayerPage(),
    ),
    SystemFunction(
      id: 'browser',
      label: 'Navigateur',
      icon: Icons.public,
      color: Colors.blueAccent,
      candidatePackages: [
        'com.android.chrome',
        'org.mozilla.firefox',
        'com.brave.browser',
      ],
      fallback: BrowserPage(),
    ),
    SystemFunction(
      id: 'tasks',
      label: 'Tâches / agenda',
      icon: Icons.task_alt,
      color: Colors.teal,
      candidatePackages: [
        'com.example.agenda_libre', // Kdenza embarqué
        'com.google.android.apps.tasks',
        'com.google.android.calendar',
      ],
    ),
    SystemFunction(
      id: 'gps',
      label: 'GPS / cartes',
      icon: Icons.navigation,
      color: Colors.redAccent,
      candidatePackages: [
        'com.google.android.apps.maps', // Google Maps
        'com.organicmaps', // Organic Maps (libre)
        'com.mapswithme.maps.pro',
      ],
    ),
    SystemFunction(
      id: 'radio',
      label: 'Radio FM',
      icon: Icons.radio,
      color: Colors.brown,
      candidatePackages: [
        'com.melophile.smart_wake_radio', // Alarm (ex-RadioR-veil) : radio web embarquée
        'com.android.fm',
        'fm.radio',
      ],
    ),
    SystemFunction(
      id: 'recorder',
      label: 'Magnétophone',
      icon: Icons.mic,
      color: Colors.red,
      candidatePackages: [
        'com.google.android.apps.soundamplifier',
        'com.android.soundrecorder',
        'com.samsung.android.soundrecorder',
      ],
      fallback: RecorderPage(),
    ),
    SystemFunction(
      id: 'calculator',
      label: 'Calculatrice',
      icon: Icons.calculate,
      color: Colors.indigo,
      candidatePackages: ['com.google.android.calculator', 'com.android.calculator2'],
      fallback: CalculatorPage(),
    ),
    SystemFunction(
      id: 'downloads',
      label: 'Téléchargements',
      icon: Icons.download,
      color: Colors.blueGrey,
      candidatePackages: [
        'com.android.providers.downloads.ui',
        'com.google.android.apps.downloads',
      ],
    ),
    SystemFunction(
      id: 'files',
      label: 'Fichiers',
      icon: Icons.folder,
      color: Colors.amber,
      candidatePackages: [
        'com.google.android.apps.nbu.files', // Files by Google
        'com.android.documentsui',
        'com.sec.android.app.myfiles',
      ],
    ),
    SystemFunction(
      id: 'scanner',
      label: 'Scanner',
      icon: Icons.qr_code_scanner,
      color: Colors.cyan,
      candidatePackages: [
        'com.google.android.apps.vision.ocr', // Google Lens
        'com.google.zxing.client.android',
      ],
      fallback: ScannerPage(),
    ),
    SystemFunction(
      id: 'weather',
      label: 'Météo',
      icon: Icons.wb_cloudy,
      color: Colors.lightBlueAccent,
      candidatePackages: [
        'com.google.android.apps.weather', // Météo Google
        'wsatlas.weather', // 1Weather
        'wangdaye.com.geometricweather', // Geometric Weather (FOSS)
      ],
      fallback: WeatherPage(),
    ),
    SystemFunction(
      id: 'share',
      label: 'Partager',
      icon: Icons.share,
      color: Colors.pink,
      candidatePackages: [],
      fallback: SharePage(),
    ),
  ];

  /// Ouvre une fonction : app installée connue d'abord, fallback embarqué ensuite.
  static Future<void> open(BuildContext context, SystemFunction fn) async {
    for (final pkg in fn.candidatePackages) {
      if (await AppsChannel.launchApp(pkg)) return;
    }
    // Fallback : mini-app embarquée
    if (fn.fallback != null) {
      if (!context.mounted) return;
      Navigator.of(context).push(MaterialPageRoute(builder: (_) => fn.fallback!));
      return;
    }
    // Fallback générique : intent Android standard
    final intent = _systemIntentFor(fn.id);
    if (intent != null) {
      await launchUrl(intent, mode: LaunchMode.externalApplication);
      return;
    }
    if (!context.mounted) return;
    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text('${fn.label} indisponible'),
        content: Text(
          fn.repoHint != null
              ? 'Installez une app compatible (ex. ${fn.repoHint}) ou utilisez la version embarquée du projet.'
              : 'Aucune app installée ne gère « ${fn.label} » et aucune mini-app embarquée n\'existe encore.',
        ),
        actions: [TextButton(onPressed: () => Navigator.of(ctx).pop(), child: const Text('OK'))],
      ),
    );
  }

  static Uri? _systemIntentFor(String id) {
    switch (id) {
      case 'phone':
        return Uri.parse('tel:');
      case 'messages':
        return Uri.parse('sms:');
      case 'contacts':
        return Uri.parse('content://contacts/people/');
      case 'camera':
        return Uri.parse('content://media/external/images/media');
      case 'gps':
        return Uri.parse('geo:0,0?q=');
      default:
        return null;
    }
  }
}
