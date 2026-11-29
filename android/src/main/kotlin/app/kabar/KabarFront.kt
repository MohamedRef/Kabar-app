package app.kabar

import android.app.Activity
import android.app.ActivityManager
import android.content.Intent

/**
 * Brings the running Kabar to the front from one of its invisible helper
 * activities ("Back to Kabar" after Google sign-in, Share to Kabar).
 *
 * Starting the launcher intent is not enough. When the running Kabar was
 * opened by the package installer (its "Open" button after a manual
 * install), its task does not match the launcher intent, so Android put a
 * second Kabar screen on top of the first in the same process. Rust and its
 * WebView run once per process, so that second screen crashed Kabar (seen
 * 2026-11-29 on v2026.11.25, signing in from Welcome right after a fresh
 * install). The task that already holds Kabar's screen moves to the front
 * instead; the launcher intent is only the fallback when there is none.
 * MainActivity is also `singleTop` (crates/app/AndroidManifest.xml).
 */
object KabarFront {
    /** dx's activity that hosts the Rust app and its WebView. */
    const val MAIN = "dev.dioxus.main.MainActivity"

    @JvmStatic
    fun bring(activity: Activity) = bring(activity, SystemTasks(activity))

    internal fun bring(activity: Activity, tasks: KabarTasks) {
        if (tasks.moveMainToFront()) return
        val launch = activity.packageManager.getLaunchIntentForPackage(activity.packageName) ?: return
        launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED)
        activity.startActivity(launch)
    }
}

/** This app's tasks, injectable for the JVM harness (android/renderer-tests). */
internal fun interface KabarTasks {
    /** Moves the task holding [KabarFront.MAIN] to the front; false when there is none. */
    fun moveMainToFront(): Boolean
}

private class SystemTasks(private val activity: Activity) : KabarTasks {
    override fun moveMainToFront(): Boolean {
        val am = activity.getSystemService(ActivityManager::class.java) ?: return false
        return try {
            val task = am.appTasks.firstOrNull { t ->
                val info = t.taskInfo
                info.baseActivity?.className == KabarFront.MAIN || info.topActivity?.className == KabarFront.MAIN
            } ?: return false
            task.moveToFront()
            true
        } catch (e: Exception) {
            // A task that just ended: start Kabar the usual way.
            false
        }
    }
}
