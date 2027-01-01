import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:geolocator/geolocator.dart';
import 'package:http/http.dart' as http;

/// Météo embarquée, légère : API Open-Meteo (open data, sans clé API),
/// UX en cartes inspirée des apps météo FOSS (Geometric Weather, Simple Weather).
class WeatherPage extends StatefulWidget {
  const WeatherPage({super.key});

  @override
  State<WeatherPage> createState() => _WeatherPageState();
}

class _WeatherPageState extends State<WeatherPage> {
  Future<Map<String, dynamic>>? _forecast;

  @override
  void initState() {
    super.initState();
    _forecast = _load();
  }

  Future<Map<String, dynamic>> _load() async {
    double lat = 48.8566, lon = 2.3522; // Paris par défaut
    try {
      final perm = await Geolocator.checkPermission();
      if (perm == LocationPermission.denied || perm == LocationPermission.deniedForever) {
        await Geolocator.requestPermission();
      }
      if (await Geolocator.isLocationServiceEnabled()) {
        final pos = await Geolocator.getCurrentPosition();
        lat = pos.latitude;
        lon = pos.longitude;
      }
    } catch (_) {
      // pas de GPS : on garde Paris
    }
    final url = Uri.parse(
      'https://api.open-meteo.com/v1/forecast?latitude=$lat&longitude=$lon'
      '&current=temperature_2m,relative_humidity_2m,apparent_temperature,weather_code,wind_speed_10m'
      '&hourly=temperature_2m,weather_code'
      '&daily=weather_code,temperature_2m_max,temperature_2m_min'
      '&timezone=auto&forecast_days=7',
    );
    final resp = await http.get(url);
    if (resp.statusCode != 200) throw Exception('Météo indisponible (${resp.statusCode})');
    final data = jsonDecode(resp.body) as Map<String, dynamic>;
    return data;
  }

  static String weatherLabel(int code) {
    if (code == 0) return 'Ensoleillé';
    if (code <= 3) return 'Nuageux';
    if (code <= 48) return 'Brouillard';
    if (code <= 67) return 'Pluie';
    if (code <= 77) return 'Neige';
    if (code <= 82) return 'Averses';
    if (code <= 86) return 'Neige fondue';
    if (code <= 95) return 'Orage';
    return 'Orage fort';
  }

  static IconData weatherIcon(int code) {
    if (code == 0) return Icons.wb_sunny;
    if (code <= 3) return Icons.cloud;
    if (code <= 48) return Icons.foggy;
    if (code <= 67) return Icons.water_drop;
    if (code <= 77) return Icons.ac_unit;
    if (code <= 86) return Icons.snowing;
    return Icons.thunderstorm;
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Météo')),
      body: FutureBuilder<Map<String, dynamic>>(
        future: _forecast,
        builder: (context, snap) {
          if (snap.connectionState == ConnectionState.waiting) {
            return const Center(child: CircularProgressIndicator());
          }
          if (snap.hasError) {
            return Center(child: Text('Erreur : ${snap.error}'));
          }
          final data = snap.data!;
          final current = data['current'] as Map<String, dynamic>;
          final hourly = (data['hourly'] as Map<String, dynamic>);
          final daily = data['daily'] as Map<String, dynamic>;
          final code = (current['weather_code'] as num).toInt();
          final hours = (hourly['time'] as List).take(12).toList();
          final temps = (hourly['temperature_2m'] as List);
          final codes = (hourly['weather_code'] as List);
          return ListView(
            padding: const EdgeInsets.all(16),
            children: [
              // Carte actuelle
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(20),
                  child: Row(
                    children: [
                      Icon(weatherIcon(code), size: 64, color: Theme.of(context).colorScheme.primary),
                      const SizedBox(width: 16),
                      Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text('${(current['temperature_2m'] as num).toStringAsFixed(0)}°C',
                              style: const TextStyle(fontSize: 44, fontWeight: FontWeight.bold)),
                          Text(weatherLabel(code), style: const TextStyle(fontSize: 18)),
                          Text('Ressenti ${(current['apparent_temperature'] as num).toStringAsFixed(0)}° · Vent ${(current['wind_speed_10m'] as num).toStringAsFixed(0)} km/h'),
                        ],
                      ),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 12),
              // Bandeau horaire
              SizedBox(
                height: 96,
                child: ListView.builder(
                  scrollDirection: Axis.horizontal,
                  itemCount: hours.length,
                  itemBuilder: (context, i) {
                    final h = DateTime.parse(hours[i] as String);
                    final c = (codes[i] as num).toInt();
                    return Container(
                      width: 64,
                      margin: const EdgeInsets.only(right: 8),
                      decoration: BoxDecoration(
                        borderRadius: BorderRadius.circular(14),
                        color: Theme.of(context).colorScheme.surfaceContainerHighest,
                      ),
                      child: Column(
                        mainAxisAlignment: MainAxisAlignment.center,
                        children: [
                          Text('${h.hour}h', style: const TextStyle(fontSize: 12)),
                          Icon(weatherIcon(c), size: 24),
                          Text('${(temps[i] as num).toStringAsFixed(0)}°', style: const TextStyle(fontWeight: FontWeight.bold)),
                        ],
                      ),
                    );
                  },
                ),
              ),
              const SizedBox(height: 12),
              // Prévisions 7 jours
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Column(
                    children: List.generate(7, (i) {
                      final d = DateTime.parse((daily['time'] as List)[i] as String);
                      final c = ((daily['weather_code'] as List)[i] as num).toInt();
                      final tMax = (daily['temperature_2m_max'] as List)[i] as num;
                      final tMin = (daily['temperature_2m_min'] as List)[i] as num;
                      return ListTile(
                        leading: Icon(weatherIcon(c)),
                        title: Text(['lun.', 'mar.', 'mer.', 'jeu.', 'ven.', 'sam.', 'dim.'][d.weekday - 1]),
                        subtitle: Text(weatherLabel(c)),
                        trailing: Text('${tMax.toStringAsFixed(0)}° / ${tMin.toStringAsFixed(0)}°'),
                      );
                    }),
                  ),
                ),
              ),
            ],
          );
        },
      ),
    );
  }
}
