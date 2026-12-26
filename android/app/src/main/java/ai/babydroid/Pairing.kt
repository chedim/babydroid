package ai.babydroid

import android.content.Context

/** The seat's address and token, kept in the app's private storage (no backup: AndroidManifest.xml). Nothing here is logged. */
class Pairing(ctx: Context) {
    private val p = ctx.getSharedPreferences("pairing", Context.MODE_PRIVATE)
    val base: String? get() = p.getString("address", null)?.let { Address.base(it) }
    val token: String? get() = p.getString("token", null)?.takeIf { it.isNotEmpty() }
    val paired: Boolean get() = base != null && token != null
    fun save(address: String, token: String) { p.edit().putString("address", address.trim()).putString("token", token.trim()).apply() }
    fun forget() { p.edit().clear().apply() }
}
