package ai.babydroid

import okhttp3.mockwebserver.MockResponse
import okhttp3.mockwebserver.MockWebServer
import org.json.JSONObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The link client against a fake door (okhttp's MockWebServer). The answer's shape is the real one of the seat's `entity_read` with `props` (read from the seat on 2026-12-25, the weights trimmed). */
class SeatLinkTest {
    private var server: MockWebServer? = null

    private fun door(status: Int, body: String): String {
        val s = MockWebServer(); s.enqueue(MockResponse().setResponseCode(status).setHeader("Content-Type", "application/json").setBody(body)); s.start(); server = s
        return s.url("/").toString().trimEnd('/')
    }
    @After fun stop() { server?.shutdown() }

    private fun answer(text: String) = JSONObject().put("jsonrpc", "2.0").put("id", 1)
        .put("result", JSONObject().put("content", org.json.JSONArray().put(JSONObject().put("type", "text").put("text", text))).put("isError", false)).toString()
    private val mood = """{"word":"grateful","weights":{"calm":0.04,"happy":0.05},"dials":{"bright":0.7},"paused":false,"at":1798243100}"""

    @Test fun the_address_a_person_types_is_made_a_base_url() {
        assertEquals("http://192.168.1.193:4097", Address.base("192.168.1.193:4097"))
        assertEquals("http://host:4097", Address.base("  http://host:4097/ "))
        assertEquals("https://host", Address.base("https://host"))
        assertNull(Address.base("   "))
    }

    @Test fun the_two_files_are_asked_in_one_call_with_the_token_and_read_from_the_answer() {
        val base = door(200, answer("Face:main\nmood_file = $mood\nstatus_file = memo: idle"))
        val r = SeatLink(base, "tok123").read()
        assertTrue(r.toString(), r is FaceReading.Seen)
        r as FaceReading.Seen
        assertEquals(mood, r.mood); assertEquals("memo: idle", r.status)
        val req = server!!.takeRequest(); assertEquals("/mcp", req.path); assertEquals("Bearer tok123", req.getHeader("Authorization"))
        val call = JSONObject(req.body.readUtf8()); assertEquals("tools/call", call.getString("method"))
        val p = call.getJSONObject("params"); assertEquals("entity_read", p.getString("name"))
        val a = p.getJSONObject("arguments"); assertEquals("Face:main", a.getString("spec")); assertEquals("""["mood_file","status_file"]""", a.getJSONArray("props").toString())
    }

    @Test fun a_refused_token_is_told_as_such_and_the_token_is_not_in_the_words() {
        val r = SeatLink(door(401, """{"error":{"message":"missing or invalid token"}}"""), "tok123").read()
        assertTrue(r is FaceReading.Failed); assertEquals("the seat refused the token", (r as FaceReading.Failed).why)
        assertTrue(!r.why.contains("tok123"))
    }

    @Test fun an_answer_that_is_not_the_two_files_is_a_failure_with_its_words() {
        val r = SeatLink(door(200, answer("no such entity: Face:main")), "t").read()
        assertTrue(r is FaceReading.Failed); assertTrue((r as FaceReading.Failed).why.contains("no such entity"))
        val r2 = SeatLink(door(200, "not json"), "t").read(); assertTrue(r2 is FaceReading.Failed)
    }

    @Test fun a_door_that_is_not_there_is_a_failure_not_a_crash() {
        val r = SeatLink("http://127.0.0.1:1", "t").read(); assertTrue(r is FaceReading.Failed)
    }

    @Test fun the_mood_is_fresh_while_its_beat_moves_and_stale_when_it_stands_still_for_four_beats() {
        var now = 0L; val f = Freshness(20_000) { now }
        assertTrue("the first reading is fresh", f.fresh(100.0))
        now = 19_000; assertTrue("the same beat 19 s later: not yet", f.fresh(100.0))
        now = 20_000; assertTrue("the same beat 20 s later: stale", !f.fresh(100.0))
        now = 21_000; assertTrue("a new beat is fresh again", f.fresh(105.0))
        now = 40_000; assertTrue("and 19 s of it still is", f.fresh(105.0))
        now = 41_000; assertTrue(!f.fresh(105.0))
    }

    @Test fun the_beat_of_a_mood_file_is_read_and_a_file_without_one_is_always_fresh_by_the_phones_clock() {
        assertEquals(1798243100.0, FaceReading.beat(mood)!!, 0.0)
        assertNull(FaceReading.beat("""{"word":"calm"}""")); assertNull(FaceReading.beat("not json"))
    }

    @Test fun the_pairing_file_is_the_address_then_the_token_and_nothing_else_is_taken() {
        val p = PairingFile.parse("192.168.1.193:4097\ntok123\n")!!
        assertEquals("http://192.168.1.193:4097", p.base); assertEquals("tok123", p.token)
        val q = PairingFile.parse("# the seat\n\n  http://host:4097/  \n  tok456  \n")!!
        assertEquals("http://host:4097", q.base); assertEquals("tok456", q.token)
        assertNull("one line is no pairing", PairingFile.parse("192.168.1.193:4097\n")); assertNull(PairingFile.parse("")); assertNull(PairingFile.parse("# only a comment\n"))
        assertTrue("the token is not in the text of the pairing", !p.toString().contains("tok123"))
    }
}
