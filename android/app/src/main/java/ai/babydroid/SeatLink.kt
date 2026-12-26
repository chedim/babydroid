package ai.babydroid

import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

/** The address a person types (`192.168.1.193:4097`, with or without `http://`) as a base url, or null for nothing. */
object Address {
    fun base(text: String): String? {
        val t = text.trim().trimEnd('/')
        if (t.isEmpty()) return null
        return if (t.startsWith("http://") || t.startsWith("https://")) t else "http://$t"
    }
}

/** The pairing file (README.md): the address on the first line, the token on the second; blank lines and `#` lines are ignored. Its text never shows the token. */
class PairingFile private constructor(val base: String, internal val token: String) {
    override fun toString() = "PairingFile($base)"
    companion object {
        fun parse(text: String): PairingFile? {
            val lines = text.lineSequence().map { it.trim() }.filter { it.isNotEmpty() && !it.startsWith("#") }.toList()
            if (lines.size < 2) return null
            val base = Address.base(lines[0]) ?: return null
            return PairingFile(base, lines[1])
        }
    }
}

/** What one read of the seat's face gave: the two files, or why not. `why` never holds the token. */
sealed class FaceReading {
    data class Seen(val mood: String, val status: String) : FaceReading()
    data class Failed(val why: String) : FaceReading()

    companion object {
        /** the seat's beat in a `mood_file` (`at`), or null when the text has none */
        fun beat(mood: String): Double? = try { JSONObject(mood).optDouble("at").takeIf { !it.isNaN() } } catch (e: Exception) { null }
    }
}

/**
 * A mood is fresh while the seat's beat moves: the seat writes the file every beat (5 s), so a beat that has stood still for [staleAfterMs] (four beats, the console's `MOOD_STALE`) means the seat or the link is down.
 * The beat is compared with itself on the phone's clock, never with the phone's time of day: the two machines' clocks need not agree.
 */
class Freshness(private val staleAfterMs: Long, private val now: () -> Long) {
    private var last: Double? = null
    private var since = 0L
    fun fresh(at: Double?): Boolean {
        val t = now()
        if (at == null) return true
        if (last == null || at != last) { last = at; since = t; return true }
        return t - since < staleAfterMs
    }
}

/**
 * The seat's door, read only: `entity_read` of `Face:main` with the props `mood_file` and `status_file` over MCP (docs/console-face.md in membrane, section 5f). The token is sent as the bearer and kept nowhere else.
 * The timeouts are proposals (3 s to connect, 5 s to read).
 */
class SeatLink(private val base: String, private val token: String) {
    fun read(): FaceReading {
        val body = JSONObject().put("jsonrpc", "2.0").put("id", 1).put("method", "tools/call").put("params", JSONObject().put("name", "entity_read")
            .put("arguments", JSONObject().put("spec", "Face:main").put("props", org.json.JSONArray().put("mood_file").put("status_file")))).toString()
        val c = try { URL("$base/mcp").openConnection() as HttpURLConnection } catch (e: Exception) { return FaceReading.Failed("not an address") }
        return try {
            c.requestMethod = "POST"; c.connectTimeout = 3_000; c.readTimeout = 5_000; c.doOutput = true
            c.setRequestProperty("Authorization", "Bearer $token"); c.setRequestProperty("Content-Type", "application/json")
            c.outputStream.use { it.write(body.toByteArray()) }
            when (val code = c.responseCode) {
                200 -> parse(c.inputStream.use { it.readBytes() }.toString(Charsets.UTF_8))
                401, 403 -> FaceReading.Failed("the seat refused the token")
                else -> FaceReading.Failed("the seat answered HTTP $code")
            }
        } catch (e: Exception) { FaceReading.Failed("seat not reachable (${e.javaClass.simpleName})") } finally { c.disconnect() }
    }

    private fun parse(answer: String): FaceReading {
        val text = try { JSONObject(answer).getJSONObject("result").getJSONArray("content").getJSONObject(0).getString("text") } catch (e: Exception) { return FaceReading.Failed("the seat's answer is not a tool result") }
        val mood = text.lineSequence().firstOrNull { it.startsWith("mood_file = ") }?.removePrefix("mood_file = ")
        val i = text.indexOf("status_file = ")
        val status = if (i >= 0) text.substring(i + "status_file = ".length).trim() else ""
        return if (mood == null) FaceReading.Failed(text.take(120)) else FaceReading.Seen(mood, status)
    }
}
