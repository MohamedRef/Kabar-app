package app.kabar

import android.app.Activity
import android.content.PreferenceStore
import android.os.UiTasks
import org.junit.jupiter.api.AfterEach
import org.junit.jupiter.api.BeforeEach
import org.junit.jupiter.api.Test
import kotlin.test.assertEquals
import kotlin.test.assertSame
import kotlin.test.assertTrue

/** A Java crash leaves its exception for the next start's diagnostics. */
class JavaCrashTest {
    private var original: Thread.UncaughtExceptionHandler? = null
    private val ended = mutableListOf<Throwable>()

    private class Previous(val ended: MutableList<Throwable>) : Thread.UncaughtExceptionHandler {
        override fun uncaughtException(t: Thread, e: Throwable) {
            ended.add(e)
        }
    }

    private object NoRecovery : RendererRecovery {
        override fun inForeground() = true
        override fun restart(activity: Activity) {}
        override fun stopProcess() {}
    }

    @BeforeEach
    fun setUp() {
        UiTasks.clear()
        original = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler(Previous(ended))
    }

    @AfterEach
    fun tearDown() {
        Thread.setDefaultUncaughtExceptionHandler(original)
    }

    @Test
    fun the_next_start_reports_the_crash_once_and_the_crash_still_happens() {
        val store = PreferenceStore()
        val run = Activity(store)
        assertEquals("", WebViewGuard.install(run, NoRecovery))
        val keeper = Thread.getDefaultUncaughtExceptionHandler()
        WebViewGuard.install(run, NoRecovery)
        assertSame(keeper, Thread.getDefaultUncaughtExceptionHandler(), "installed once per process")

        val crash = IllegalStateException("second MainActivity", RuntimeException("already initialized"))
        keeper!!.uncaughtException(Thread.currentThread(), crash)
        assertEquals(listOf<Throwable>(crash), ended, "the previous handler still ends the process")

        val next = WebViewGuard.install(Activity(store), NoRecovery)
        assertTrue(next.contains("Java crash on thread ${Thread.currentThread().name}: java.lang.IllegalStateException: second MainActivity"), next)
        assertTrue(next.contains("  at app.kabar.JavaCrashTest."), next)
        assertTrue(next.contains("  caused by java.lang.RuntimeException: already initialized"), next)
        assertEquals("", WebViewGuard.install(Activity(store), NoRecovery))
    }
}
