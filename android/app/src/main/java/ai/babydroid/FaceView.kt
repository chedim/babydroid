package ai.babydroid

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Typeface
import android.os.SystemClock
import android.util.Log
import android.view.View

/**
 * The babyos text UI on a phone: a grid of cells, 8 by 16 px (a proposal), row 0 the status bar, the face centered in the canvas below it, the subtitle row at the bottom (README.md: the layout is the crate's).
 * The head layer is green phosphor and the accent layer amber, 16 steps of brightness each (proposals); a paused seat is drawn dimmed. The app reads entities and draws what they say: nothing here asks Android about the seat.
 */
class FaceView(ctx: Context) : View(ctx) {
    private val cellW = 8; private val cellH = 16
    private val ramp = " .'`:-~=+*oxX#%@".toCharArray()
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { typeface = Typeface.MONOSPACE; textSize = 20f }
    private var baseline = 0f
    @Volatile private var face: Face? = null
    @Volatile var status: String = ""
    private var paused = false
    private val start = SystemClock.elapsedRealtime()
    private var lastRender = -1000L
    private var frames = 0; private var renderMs = 0L; private var drawMs = 0L
    private val head = IntArray(16) { shade(0x33, 0xff, 0x66, it) }
    private val accent = IntArray(16) { shade(0xff, 0xb0, 0x00, it) }
    private val dimmed = 0.45f      // proposal: how much of its brightness a paused face keeps

    init {
        setBackgroundColor(Color.BLACK)
        paint.textSize = 20f * cellW / paint.measureText("M")
        val m = paint.fontMetrics; baseline = (cellH - (m.descent - m.ascent)) / 2 - m.ascent
    }
    private fun shade(r: Int, g: Int, b: Int, k: Int): Int { val s = 0.35f + 0.65f * k / 15f; return Color.rgb((r * s).toInt(), (g * s).toInt(), (b * s).toInt()) }

    fun setMood(text: String?) { face?.setMood(text) }

    /** a new size (the first one, or the phone turned): the same face on a new grid; its mood and clock carry on */
    override fun onSizeChanged(w: Int, h: Int, ow: Int, oh: Int) {
        val cols = w / cellW; val rows = h / cellH; val f = face
        if (f == null) { face = Face(cols, rows).takeIf { it.ok } ?: run { status = "the screen is too small for a face"; null } }
        else if (!f.resize(cols, rows)) status = "the screen is too small for a face"
    }

    override fun onDraw(canvas: Canvas) {
        val f = face; val t0 = SystemClock.elapsedRealtime()
        if (f != null && t0 - lastRender >= 33) { paused = f.render(t0 - start); lastRender = t0 }
        val t1 = SystemClock.elapsedRealtime()
        paint.color = if (paused) scaled(head[10], dimmed) else head[10]
        canvas.drawText(status.take(width / cellW), 0f, baseline, paint)
        if (f != null) {
            for (j in 0 until f.rows) for (i in 0 until f.cols) {
                val b = f.bytes[j * f.cols + i].toInt(); val g = b and 0x0f; if (g == 0) continue
                val c = if (b and 0x10 != 0) accent[g] else head[g]
                paint.color = if (paused) scaled(c, dimmed) else c
                canvas.drawText(ramp, g, 1, (i * cellW).toFloat(), j * cellH + baseline, paint)
            }
        }
        val t2 = SystemClock.elapsedRealtime(); renderMs += t1 - t0; drawMs += t2 - t1
        if (++frames == 120) { Log.i("Babydroid", "120 frames: render ${renderMs / 120.0} ms, draw ${drawMs / 120.0} ms a frame, grid ${f?.cols}x${f?.rows}"); frames = 0; renderMs = 0; drawMs = 0 }
        postInvalidateOnAnimation()
    }
    private fun scaled(c: Int, k: Float) = Color.rgb((Color.red(c) * k).toInt(), (Color.green(c) * k).toInt(), (Color.blue(c) * k).toInt())

    override fun onDetachedFromWindow() { face?.close(); face = null; super.onDetachedFromWindow() }
}
