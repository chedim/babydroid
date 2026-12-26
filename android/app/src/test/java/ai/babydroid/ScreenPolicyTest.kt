package ai.babydroid

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/** Over the lock screen (README.md): shown above the keyguard and waking the display, never dismissing it. */
class ScreenPolicyTest {
    @Test fun the_activity_shows_over_the_lock_and_wakes_the_display_and_keeps_the_screen_on_only_while_plugged_in() {
        assertTrue(ScreenPolicy.SHOW_WHEN_LOCKED); assertTrue(ScreenPolicy.TURN_SCREEN_ON)
        assertTrue(ScreenPolicy.keepScreenOn(plugged = true)); assertFalse(ScreenPolicy.keepScreenOn(plugged = false))
    }

    @Test fun nothing_in_the_app_asks_to_dismiss_the_keyguard_or_touches_the_lock_settings() {
        val src = File("src/main").walkTopDown().filter { it.isFile && (it.extension == "kt" || it.extension == "xml") }.toList()
        assertTrue("the sources are found from the test's folder", src.any { it.name == "MainActivity.kt" })
        for (f in src) { val t = f.readText()
            for (bad in listOf("requestDismissKeyguard", "KeyguardManager", "FLAG_DISMISS_KEYGUARD", "dismiss-keyguard", "LockSettings", "WRITE_SECURE_SETTINGS")) assertFalse("${f.name} mentions $bad", t.contains(bad)) }
    }
}
