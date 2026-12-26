package ai.babydroid

/** What the activity asks of the screen (README.md, "Over the lock screen"), in one place: shown above the lock and waking the display, never unlocking it; kept on only while plugged in (a proposal). */
object ScreenPolicy {
    const val SHOW_WHEN_LOCKED = true
    const val TURN_SCREEN_ON = true
    fun keepScreenOn(plugged: Boolean): Boolean = plugged
}
