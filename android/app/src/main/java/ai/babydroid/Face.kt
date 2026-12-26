package ai.babydroid

/** The face crate (`face/`, libbabydroid_face.so) on a grid of [cols] by [rows] cells. [bytes] is the last frame: a byte a cell, the glyph in the low four bits and 0x10 for the accent layer. */
class Face(val cols: Int, val rows: Int) : AutoCloseable {
    private var handle: Long = nativeNew(cols, rows)
    val ok: Boolean get() = handle != 0L
    val bytes = ByteArray(cols * rows)

    /** the seat's `mood_file`; null goes back to the demo. False when the text is not a mood file (the face then shows the demo). */
    @Synchronized fun setMood(text: String?): Boolean = handle != 0L && nativeSetMood(handle, text) == 0
    /** draws the frame at [tMs] into [bytes]; true when the seat is paused */
    @Synchronized fun render(tMs: Long): Boolean = handle != 0L && nativeRender(handle, tMs, bytes) == 1
    @Synchronized override fun close() { if (handle != 0L) { nativeFree(handle); handle = 0L } }

    private external fun nativeNew(cols: Int, rows: Int): Long
    private external fun nativeSetMood(handle: Long, text: String?): Int
    private external fun nativeRender(handle: Long, tMs: Long, out: ByteArray): Int
    private external fun nativeFree(handle: Long)

    companion object { init { System.loadLibrary("babydroid_face") } }
}
