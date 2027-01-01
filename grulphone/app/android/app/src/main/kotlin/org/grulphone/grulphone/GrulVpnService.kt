package org.grulphone.grulphone

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.net.VpnService
import android.os.Build
import android.os.ParcelFileDescriptor

/**
 * Pare-feu applicatif local (idée GrapheneOS : toggle réseau par app, sans root).
 * Un VpnService local intercepte le trafic et bloque les UID des apps placées
 * sur la liste "sans Internet". Aucun paquet ne sort vers un serveur externe :
 * tout reste sur l'appareil.
 */
class GrulVpnService : VpnService() {

    private var tunInterface: ParcelFileDescriptor? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val prefs = prefs()
        if (!prefs.getBoolean(KEY_VPN_ALLOWED, false)) {
            stopSelf()
            return START_NOT_STICKY
        }
        startForegroundCompat()
        rebuildTunnel()
        return START_STICKY
    }

    private fun rebuildTunnel() {
        closeTunnel()
        val blocked = blockedPackages().toSet()
        try {
            val builder = Builder()
                .setSession("Grulphone Firewall")
                .addAddress("10.99.0.2", 32)
                .addRoute("0.0.0.0", 0)
                .addDnsServer("1.1.1.1")
                .setMtu(1280)
                // addDisallowedApplication bloque chaque app de la liste ; le reste passe.
            for (pkg in blocked) {
                try {
                    builder.addDisallowedApplication(pkg)
                } catch (e: Exception) {
                    // package désinstallé entre-temps : on ignore
                }
            }
            tunInterface = builder.establish()
        } catch (e: Exception) {
            stopSelf()
        }
    }

    private fun closeTunnel() {
        try {
            tunInterface?.close()
        } catch (_: Exception) {
        }
        tunInterface = null
    }

    override fun onDestroy() {
        closeTunnel()
        super.onDestroy()
    }

    override fun onRevoke() {
        closeTunnel()
        prefs().edit().putBoolean(KEY_VPN_ALLOWED, false).apply()
        super.onRevoke()
    }

    private fun startForegroundCompat() {
        val nm = getSystemService(NotificationManager::class.java)
        val channelId = "grulphone_firewall"
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            nm.createNotificationChannel(
                NotificationChannel(channelId, "Pare-feu Grulphone", NotificationManager.IMPORTANCE_LOW)
            )
        }
        val intent = Intent(this, MainActivity::class.java)
        val pi = PendingIntent.getActivity(
            this, 0, intent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        )
        val notif: Notification = Notification.Builder(this, channelId)
            .setContentTitle("Pare-feu Grulphone actif")
            .setContentText("Certaines apps n'ont pas accès à Internet")
            .setSmallIcon(android.R.drawable.ic_lock_lock)
            .setContentIntent(pi)
            .build()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(NOTIF_ID, notif, android.content.pm.ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        } else {
            startForeground(NOTIF_ID, notif)
        }
    }

    companion object {
        private const val NOTIF_ID = 99
        private const val KEY_VPN_ALLOWED = "vpn_allowed"
        private const val KEY_BLOCKED = "blocked_packages"

        private fun prefs(context: Context): SharedPreferences =
            context.getSharedPreferences("grulphone_security", Context.MODE_PRIVATE)

        private fun prefs(): SharedPreferences =
            // Contexte service : on passe par une instance statique alimentée au démarrage
            staticContext?.getSharedPreferences("grulphone_security", Context.MODE_PRIVATE)
                ?: throw IllegalStateException("GrulVpnService non initialisé")

        @Volatile
        private var staticContext: Context? = null

        @Volatile
        private var activeFlag = false

        fun attachContext(context: Context) {
            staticContext = context.applicationContext
        }

        fun setVpnAllowed(allowed: Boolean) {
            val ctx = staticContext ?: return
            prefs(ctx).edit().putBoolean(KEY_VPN_ALLOWED, allowed).apply()
        }

        fun setFirewall(context: Context, enable: Boolean, blocked: List<String>) {
            attachContext(context)
            prefs(context).edit()
                .putBoolean(KEY_VPN_ALLOWED, enable)
                .putStringSet(KEY_BLOCKED, blocked.toSet())
                .apply()
            val intent = Intent(context, GrulVpnService::class.java)
            if (enable) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    context.startForegroundService(intent)
                } else {
                    context.startService(intent)
                }
                activeFlag = true
            } else {
                context.stopService(intent)
                activeFlag = false
            }
        }

        fun isActive(): Boolean = activeFlag

        fun blockedPackages(): List<String> {
            val ctx = staticContext ?: return emptyList()
            return prefs(ctx).getStringSet(KEY_BLOCKED, emptySet())?.toList() ?: emptyList()
        }
    }
}
