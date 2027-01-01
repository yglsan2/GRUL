package org.grulphone.grulphone

import android.content.Context
import android.content.pm.PackageManager
import org.json.JSONObject

/**
 * Pont vers le cœur Rust (grul-core, compilé en libgrulcore.so via cargo-ndk, voir ../../core-rs).
 * Si la librairie native n'est pas embarquée (build Flutter standard), on retombe
 * proprement sur des implémentations Kotlin équivalentes : l'app reste fonctionnelle.
 */
object GrulCoreBridge {

    private var nativeLoaded = false

    init {
        nativeLoaded = try {
            System.loadLibrary("grulcore")
            true
        } catch (e: UnsatisfiedLinkError) {
            false
        }
    }

    private external fun nativeSecureRandomHex(bytes: Int): String
    private external fun nativeSha256Hex(data: String): String
    private external fun nativeScorePermissions(appsJson: String): String
    private external fun nativeResolveBlockedUids(blockedPackagesJson: String, pmJson: String): String

    fun engineInfo(): String {
        return JSONObject()
            .put("native", nativeLoaded)
            .put("engine", if (nativeLoaded) "grul-core-rs (Rust/JNI)" else "kotlin-fallback")
            .put("lang", if (nativeLoaded) "rust" else "kotlin")
            .toString()
    }

    fun secureRandomHex(bytes: Int): String {
        if (nativeLoaded) return nativeSecureRandomHex(bytes)
        val rnd = java.security.SecureRandom()
        val buf = ByteArray(bytes)
        rnd.nextBytes(buf)
        return buf.joinToString("") { "%02x".format(it) }
    }

    fun sha256Hex(data: String): String {
        if (nativeLoaded) return nativeSha256Hex(data)
        val md = java.security.MessageDigest.getInstance("SHA-256")
        return md.digest(data.toByteArray(Charsets.UTF_8)).joinToString("") { "%02x".format(it) }
    }

    /** Score de risque 0..100 pour chaque app, calculé côté Rust (rapide, hors thread UI). */
    fun scorePermissions(appsJson: String): String {
        if (nativeLoaded) return nativeScorePermissions(appsJson)
        // Fallback Kotlin : mêmes heuristiques que core-rs (voir core-rs/src/lib.rs)
        val dangerous = setOf(
            "android.permission.READ_CONTACTS", "android.permission.ACCESS_FINE_LOCATION",
            "android.permission.CAMERA", "android.permission.RECORD_AUDIO",
            "android.permission.READ_SMS", "android.permission.CALL_PHONE",
            "android.permission.QUERY_ALL_PACKAGES", "android.permission.SYSTEM_ALERT_WINDOW",
            "android.permission.REQUEST_INSTALL_PACKAGES", "android.permission.BIND_ACCESSIBILITY_SERVICE"
        )
        val arr = org.json.JSONArray(appsJson)
        val out = org.json.JSONArray()
        for (i in 0 until arr.length()) {
            val app = arr.getJSONObject(i)
            val perms = app.optJSONArray("permissions") ?: org.json.JSONArray()
            var score = 0
            for (j in 0 until perms.length()) {
                if (perms.getString(j) in dangerous) score += 20
            }
            if (perms.length() > 15) score += 10
            out.put(JSONObject()
                .put("package", app.getString("package"))
                .put("score", score.coerceAtMost(100))
                .put("permissionCount", perms.length()))
        }
        return out.toString()
    }

    /** Convertit les packages bloqués en UID Android (résolution PackageManager passée en JSON). */
    fun buildFirewallRules(context: Context, json: String): String {
        val blocked = JSONObject(json).optJSONArray("blockedPackages") ?: org.json.JSONArray()
        val pm = context.packageManager
        val pmJson = org.json.JSONArray()
        for (i in 0 until blocked.length()) {
            val pkg = blocked.getString(i)
            try {
                val uid = pm.getPackageInfo(pkg, 0).applicationInfo?.uid ?: -1
                pmJson.put(JSONObject().put("package", pkg).put("uid", uid))
            } catch (e: Exception) {
                pmJson.put(JSONObject().put("package", pkg).put("uid", -1))
            }
        }
        if (nativeLoaded) return nativeResolveBlockedUids(blocked.toString(), pmJson.toString())
        return pmJson.toString()
    }
}
