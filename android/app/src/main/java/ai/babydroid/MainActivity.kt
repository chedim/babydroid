package ai.babydroid

import android.app.Activity
import android.graphics.Color
import android.content.Intent
import android.content.IntentFilter
import android.os.BatteryManager
import android.os.Bundle
import android.os.SystemClock
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit

/** Memo's face on the screen. With no seat paired it shows the demo; a long press opens the pairing (address and token, typed once). */
class MainActivity : Activity() {
    private lateinit var pairing: Pairing
    private lateinit var view: FaceView
    private lateinit var form: LinearLayout
    private val pool = Executors.newSingleThreadScheduledExecutor()
    private var poll: ScheduledFuture<*>? = null
    private var freshness = Freshness(20_000) { SystemClock.elapsedRealtime() }     // four beats of 5 s: the console's MOOD_STALE

    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        setShowWhenLocked(ScreenPolicy.SHOW_WHEN_LOCKED); setTurnScreenOn(ScreenPolicy.TURN_SCREEN_ON)
        window.attributes = window.attributes.also { it.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES }
        pairing = Pairing(this); view = FaceView(this); form = pairingForm()
        view.setOnLongClickListener { form.visibility = View.VISIBLE; true }
        setContentView(FrameLayout(this).apply { addView(view); addView(form, FrameLayout.LayoutParams(-1, -2, Gravity.CENTER)) })
        form.visibility = if (pairing.paired) View.GONE else View.VISIBLE
    }

    override fun onResume() {
        super.onResume(); window.insetsController?.hide(WindowInsets.Type.systemBars())
        poll = pool.scheduleWithFixedDelay({ tick() }, 0, 1, TimeUnit.SECONDS)     // once a second: the seat writes the file every 5 s
    }
    override fun onPause() { poll?.cancel(false); super.onPause() }
    override fun onDestroy() { pool.shutdownNow(); super.onDestroy() }

    /** the screen stays on while the phone is plugged in and may time out on the battery */
    private fun applyKeepOn() {
        val plugged = (registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))?.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) ?: 0) != 0
        if (ScreenPolicy.keepScreenOn(plugged)) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON) else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }

    private fun tick() {
        runOnUiThread { applyKeepOn() }
        val base = pairing.base; val token = pairing.token
        if (base == null || token == null) { view.setMood(null); view.status = "demo (no seat paired)"; return }
        when (val r = SeatLink(base, token).read()) {
            is FaceReading.Seen -> if (freshness.fresh(FaceReading.beat(r.mood))) { view.setMood(r.mood); view.status = r.status } else view.status = "seat not answering"
            is FaceReading.Failed -> view.status = "seat not answering: ${r.why}".take(80)
        }
    }

    private fun pairingForm(): LinearLayout {
        val address = EditText(this).apply { hint = "seat address, e.g. 192.168.1.10:4097"; setSingleLine(); setTextColor(Color.WHITE); setHintTextColor(Color.GRAY) }
        val token = EditText(this).apply { hint = "token"; setSingleLine(); inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD; setTextColor(Color.WHITE); setHintTextColor(Color.GRAY) }
        val pair = Button(this).apply { text = "pair" }
        val demo = Button(this).apply { text = "demo (forget the seat)" }
        pair.setOnClickListener {
            pairing.save(address.text.toString(), token.text.toString()); token.setText(""); freshness = Freshness(20_000) { SystemClock.elapsedRealtime() }; form.visibility = View.GONE
        }
        demo.setOnClickListener { pairing.forget(); form.visibility = View.GONE }
        return LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setBackgroundColor(Color.argb(230, 0, 0, 0)); setPadding(32, 32, 32, 32)
            addView(TextView(context).apply { text = "pair with a seat"; setTextColor(Color.rgb(0x33, 0xff, 0x66)) })
            addView(address); addView(token); addView(pair); addView(demo)
        }
    }
}
