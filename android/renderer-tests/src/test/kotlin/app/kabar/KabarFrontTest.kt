package app.kabar

import android.app.Activity
import android.app.ActivityManager
import android.content.ComponentName
import android.content.Intent
import org.junit.jupiter.api.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/**
 * "Back to Kabar" after Google sign-in must never start a second Kabar
 * screen: one in the same process crashed the app (v2026.11.25, Welcome
 * sign-in right after the package installer opened Kabar).
 */
class KabarFrontTest {
    private fun task(base: String?, top: String? = base, gone: Boolean = false) = ActivityManager.AppTask(
        ActivityManager.RecentTaskInfo(base?.let { ComponentName("app.kabar", it) }, top?.let { ComponentName("app.kabar", it) }),
        gone,
    )

    private fun helper(vararg tasks: ActivityManager.AppTask): Activity {
        val activity = Activity()
        activity.setService(ActivityManager::class.java, ActivityManager().apply { appTasks = tasks.toList() })
        return activity
    }

    @Test
    fun the_running_kabar_comes_to_the_front_without_a_second_screen() {
        val own = task("app.kabar.SignInReturnActivity")
        val kabar = task(KabarFront.MAIN)
        val activity = helper(own, kabar)

        KabarFront.bring(activity)

        assertTrue(kabar.movedToFront)
        assertEquals(false, own.movedToFront)
        assertEquals(emptyList(), activity.startedActivities, "no launcher intent: it can add a second MainActivity")
    }

    @Test
    fun a_kabar_screen_under_a_picker_is_still_found() {
        val kabar = task(base = "app.kabar.ImagePickActivity", top = KabarFront.MAIN)
        val activity = helper(kabar)

        KabarFront.bring(activity)

        assertTrue(kabar.movedToFront)
        assertEquals(emptyList(), activity.startedActivities)
    }

    @Test
    fun with_kabar_not_running_it_starts_the_way_the_launcher_does() {
        val activity = helper(task("app.kabar.SignInReturnActivity"))

        KabarFront.bring(activity)

        val started = activity.startedActivities.single()
        assertEquals(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED, started.flags)
    }

    @Test
    fun a_task_that_just_ended_falls_back_to_starting_kabar() {
        val activity = helper(task(KabarFront.MAIN, gone = true))

        KabarFront.bring(activity)

        assertEquals(1, activity.startedActivities.size)
    }

    @Test
    fun without_the_task_service_it_still_starts_kabar() {
        val activity = Activity()

        KabarFront.bring(activity) { false }

        assertEquals(1, activity.startedActivities.size)
    }
}
