package ai.babydroid

import android.content.Context
import java.io.File

/** The seat's address and token, kept in the app's private storage (no backup: AndroidManifest.xml). Nothing here is logged. */
class Pairing(ctx: Context) {
    private val p = ctx.getSharedPreferences("pairing", Context.MODE_PRIVATE)
    private val file = File(ctx.filesDir, "pairing")
    /** the pairing file (README.md) when there is one and it reads; else what the form saved */
    private fun fromFile(): PairingFile? = try { if (file.isFile) PairingFile.parse(file.readText()) else null } catch (e: Exception) { null }
    val base: String? get() = fromFile()?.base ?: p.getString("address", null)?.let { Address.base(it) }
    val token: String? get() = fromFile()?.token ?: p.getString("token", null)?.takeIf { it.isNotEmpty() }
    val paired: Boolean get() = base != null && token != null
    fun save(address: String, token: String) { p.edit().putString("address", address.trim()).putString("token", token.trim()).apply() }
    fun forget() { p.edit().clear().apply(); file.delete() }
}
