import 'package:flutter/material.dart';

import 'services/apps_channel.dart';

/// Tiroir d'apps : liste toutes les applications Android installées
/// et les lance d'un tap (comme un lanceur système classique).
class AppsDrawer extends StatefulWidget {
  const AppsDrawer({super.key});

  @override
  State<AppsDrawer> createState() => _AppsDrawerState();
}

class _AppsDrawerState extends State<AppsDrawer> {
  late Future<List<InstalledApp>> _apps;
  String _query = '';

  @override
  void initState() {
    super.initState();
    _apps = AppsChannel.listApps();
  }

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 18, 20, 8),
          child: TextField(
            decoration: const InputDecoration(
              hintText: 'Rechercher une app…',
              prefixIcon: Icon(Icons.search),
              border: OutlineInputBorder(borderRadius: BorderRadius.all(Radius.circular(14))),
              isDense: true,
            ),
            onChanged: (v) => setState(() => _query = v.trim().toLowerCase()),
          ),
        ),
        Expanded(
          child: FutureBuilder<List<InstalledApp>>(
            future: _apps,
            builder: (context, snapshot) {
              if (snapshot.connectionState == ConnectionState.waiting) {
                return const Center(child: CircularProgressIndicator());
              }
              final all = snapshot.data ?? const [];
              final filtered = _query.isEmpty
                  ? all
                  : all.where((a) => a.label.toLowerCase().contains(_query)).toList();
              if (filtered.isEmpty) {
                return const Center(child: Text('Aucune app trouvée'));
              }
              return GridView.builder(
                padding: const EdgeInsets.all(16),
                gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                  crossAxisCount: 4,
                  mainAxisSpacing: 14,
                  crossAxisSpacing: 10,
                  childAspectRatio: 0.78,
                ),
                itemCount: filtered.length,
                itemBuilder: (context, i) {
                  final app = filtered[i];
                  return InkWell(
                    borderRadius: BorderRadius.circular(16),
                    onTap: () => AppsChannel.launchApp(app.package),
                    child: Column(
                      children: [
                        CircleAvatar(
                          radius: 26,
                          child: Text(
                            app.label.isNotEmpty ? app.label.characters.first.toUpperCase() : '?',
                            style: const TextStyle(fontSize: 22, fontWeight: FontWeight.bold),
                          ),
                        ),
                        const SizedBox(height: 6),
                        Text(
                          app.label,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          textAlign: TextAlign.center,
                          style: const TextStyle(fontSize: 11),
                        ),
                      ],
                    ),
                  );
                },
              );
            },
          ),
        ),
      ],
    );
  }
}
