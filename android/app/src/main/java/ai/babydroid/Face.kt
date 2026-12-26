package ai.babydroid

/** The face crate (`face/`, libbabydroid_face.so) on the screen's grid of [cols] by [rows] cells: row 0 the status bar, the face in the canvas, the subtitle row (face/src/screen.rs). [bytes] is the last frame of the whole grid: a byte a cell, the glyph in the low four bits and 0x10 for the accent layer. */
class Face(cols: Int, rows: Int) : AutoCloseable {
    var cols = cols; private set
    var rows = rows; private set
    private var handle: Long = nativeNew(cols, rows)
    val ok: Boolean get() = handle != 0L
    var bytes = ByteArray(cols * rows); private set

    /** the seat's `mood_file`; null goes back to the demo. False when the text is not a mood file (the face then shows the demo). */
    @Synchronized fun setMood(text: String?): Boolean = handle != 0L && nativeSetMood(handle, text) == 0
    /** draws the frame at [tMs] into [bytes]; true when the seat is paused */
    @Synchronized fun render(tMs: Long): Boolean = handle != 0L && nativeRender(handle, tMs, bytes) == 1
    /** the screen turned or resized: a new grid, the mood and the clock kept. False when the size is too small to draw a head (the old grid stays). */
    @Synchronized fun resize(cols: Int, rows: Int): Boolean {
        if (handle == 0L || nativeResize(handle, cols, rows) != 0) return false
        this.cols = cols; this.rows = rows; bytes = ByteArray(cols * rows); return true
    }
    @Synchronized override fun close() { if (handle != 0L) { nativeFree(handle); handle = 0L } }

    private external fun nativeNew(cols: Int, rows: Int): Long
    private external fun nativeSetMood(handle: Long, text: String?): Int
    private external fun nativeRender(handle: Long, tMs: Long, out: ByteArray): Int
    private external fun nativeResize(handle: Long, cols: Int, rows: Int): Int
    private external fun nativeFree(handle: Long)

    companion object { init { System.loadLibrary("babydroid_face") } }
}
