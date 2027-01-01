package org.grulphone.grulphone

import android.content.Intent
import android.content.pm.PackageManager
import android.net.VpnService
import android.os.Bundle
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import org.json.JSONArray
import org.json.JSONObject

class MainActivity : FlutterActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        GrulVpnService.attachContext(this)
    }

    private val appsChannel = "grulphone/apps"
    private val securityChannel = "grulphone/security"
    private val coreChannel = "grulphone/core"

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)

        // --- Liste et lancement des apps installées (comme un lanceur système) ---
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, appsChannel)
            .setMethodCallHandler { call, result ->
                when (call.method) {
                    "listApps" -> result.success(listInstalledApps())
                    "launchApp" -> {
                        val pkg = call.argument<String>("package") ?: ""
                        result.success(launchApp(pkg))
                    }
                    else -> result.notImplemented()
                }
            }

        // --- Centre sécurité : audit des permissions + pare-feu par app ---
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, securityChannel)
            .setMethodCallHandler { call, result ->
                when (call.method) {
                    "auditPermissions" -> result.success(auditPermissions())
                    "requestVpn" -> result.success(requestVpnPermission())
                    "setFirewall" -> {
                        val blocked = call.argument<List<String>>("blockedPackages") ?: emptyList()
                        val enable = call.argument<Boolean>("enable") ?: false
                        GrulVpnService.setFirewall(context, enable, blocked)
                        result.success(true)
                    }
                    "firewallActive" -> result.success(GrulVpnService.isActive())
                    "blockedPackages" -> result.success(GrulVpnService.blockedPackages())
                    "deviceStatus" -> result.success(deviceStatus())
                    else -> result.notImplemented()
                }
            }

        // --- Navigateur embarqué : filtrage des trackers par le cœur Rust ---
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "grulphone/browser")
            .setMethodCallHandler { call, result ->
                when (call.method) {
                    "isTracker" -> {
                        val url = call.argument<String>("url") ?: ""
                        val host = try {
                            java.net.URI(url).host ?: url.substringAfter("://").substringBefore("/")
                        } catch (e: Exception) {
                            url
                        }
                        result.success(GrulCoreBridge.isTracker(host))
                    }
                    else -> result.notImplemented()
                }
            }

        // --- Pont vers le cœur Rust (grul-core) : RNG sécurisé, audit rapide, règles pare-feu ---
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, coreChannel)
            .setMethodCallHandler { call, result ->
                try {
                    when (call.method) {
                        "secureRandomHex" -> {
                            val n = call.argument<Int>("bytes") ?: 32
                            result.success(GrulCoreBridge.secureRandomHex(n))
                        }
                        "sha256Hex" -> {
                            val data = call.argument<String>("data") ?: ""
                            result.success(GrulCoreBridge.sha256Hex(data))
                        }
                        "scorePermissions" -> {
                            // JSON: [{package, permissions:[...]}] -> score de risque 0..100 par app
                            val raw = call.argument<String>("appsJson") ?: "[]"
                            result.success(GrulCoreBridge.scorePermissions(raw))
                        }
                        "buildFirewallRules" -> {
                            // JSON: {blockedPackages:[...]} -> uids bloqués (résolution via PackageManager + Rust)
                            val raw = call.argument<String>("json") ?: "{}"
                            result.success(GrulCoreBridge.buildFirewallRules(context, raw))
                        }
                        "engineInfo" -> result.success(GrulCoreBridge.engineInfo())
                        else -> result.notImplemented()
                    }
                } catch (e: Exception) {
                    result.error("GRUL_CORE_ERROR", e.message, null)
                }
            }
    }

    private fun listInstalledApps(): String {
        val pm = packageManager
        val intent = Intent(Intent.ACTION_MAIN, null).apply {
            addCategory(Intent.CATEGORY_LAUNCHER)
        }
        val apps = pm.queryIntentActivities(intent, 0)
            .mapNotNull { ri ->
                val ai = ri.activityInfo ?: return@mapNotNull null
                val pkg = ai.packageName
                if (pkg == packageName) return@mapNotNull null // ne pas se lister soi-même
                JSONObject()
                    .put("package", pkg)
                    .put("label", ri.loadLabel(pm).toString())
            }
            .sortedBy { it.getString("label").lowercase() }
        return JSONArray(apps).toString()
    }

    private fun launchApp(pkg: String): Boolean {
        val intent = packageManager.getLaunchIntentForPackage(pkg) ?: return false
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        return try {
            startActivity(intent)
            true
        } catch (e: Exception) {
            false
        }
    }

    private fun auditPermissions(): String {
        val pm = packageManager
        val intent = Intent(Intent.ACTION_MAIN, null).apply { addCategory(Intent.CATEGORY_LAUNCHER) }
        val result = JSONArray()
        for (ri in pm.queryIntentActivities(intent, 0)) {
            val ai = ri.activityInfo ?: continue
            val pkg = ai.packageName
            if (pkg == packageName) continue
            val perms = try {
                pm.getPackageInfo(pkg, PackageManager.PackageInfoFlags.of(PackageManager.GET_PERMISSIONS.toLong()))
                    .requestedPermissions?.toList() ?: emptyList()
            } catch (e: Exception) {
                emptyList()
            }
            result.put(JSONObject().put("package", pkg).put("permissions", JSONArray(perms)))
        }
        return result.toString()
    }

    /// Statut appareil pour le pré-vol de l'installation : batterie, stockage, OS.
    private fun deviceStatus(): String {
        val ifilter = Intent(Intent.ACTION_BATTERY_CHANGED)
        val battery = registerReceiver(null, ifilter)
        val level = battery?.getIntExtra("level", -1) ?: -1
        val scale = battery?.getIntExtra("scale", 100) ?: 100
        val batteryPct = if (scale > 0) level * 100 / scale else -1
        val stat = android.os.StatFs(filesDir.absolutePath)
        val freeBytes = stat.availableBytes
        val androidVersion = android.os.Build.VERSION.RELEASE
        val model = android.os.Build.MODEL
        return JSONObject()
            .put("batteryPct", batteryPct)
            .put("freeStorageBytes", freeBytes)
            .put("androidVersion", androidVersion)
            .put("model", model)
            .toString()
    }

    private fun requestVpnPermission(): Boolean {
        val intent = VpnService.prepare(context)
        if (intent != null) {
            startActivityForResult(intent, VPN_REQUEST_CODE)
            return true // la réponse arrive dans onActivityResult, le service confirmera
        }
        return true // null = permission déjà accordée
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == VPN_REQUEST_CODE) {
            GrulVpnService.setVpnAllowed(resultCode == RESULT_OK)
        }
    }

    companion object {
        private const val VPN_REQUEST_CODE = 4242
    }
}
