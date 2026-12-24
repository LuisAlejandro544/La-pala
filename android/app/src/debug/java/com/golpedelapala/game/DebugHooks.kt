package com.golpedelapala.game

import android.app.Activity
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.GradientDrawable
import android.util.TypedValue
import android.view.Gravity
import android.view.ViewGroup
import android.widget.PopupWindow
import android.widget.TextView
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File

/**
 * Gancho de depuración (solo compilado en el APK Debug).
 * Muestra un botón flotante discreto "LOG" usando `PopupWindow` no-focalizable para
 * mantenerse siempre visible sobre la superficie nativa Vulkan de `NativeActivity` sin
 * bloquear los toques del juego. Al tocarlo abre la pantalla `DebugLogActivity`.
 * Actualiza el contador de errores/avisos en segundo plano con corrutinas (`Dispatchers.IO`).
 */
class DebugHooks(
    private val activity: Activity,
    private val scope: CoroutineScope,
) {
    private var logButton: TextView? = null
    private var popup: PopupWindow? = null
    private var pollJob: Job? = null
    private var attached = false

    fun attach() {
        attached = true
        showPopupWhenReady()
    }

    fun onResume() {
        if (!attached) return
        if (popup?.isShowing != true) {
            showPopupWhenReady()
        }
        if (pollJob?.isActive != true) {
            startPolling()
        }
    }

    fun onPause() {
        pollJob?.cancel()
        pollJob = null
        dismissPopup()
    }

    fun dispose() {
        attached = false
        pollJob?.cancel()
        pollJob = null
        dismissPopup()
        logButton = null
    }

    private fun showPopupWhenReady() {
        val decor = activity.window?.decorView ?: return
        decor.post {
            if (!attached || activity.isFinishing || activity.isDestroyed) return@post
            if (decor.windowToken == null || popup?.isShowing == true) return@post

            val density = activity.resources.displayMetrics.density
            val btn = logButton ?: TextView(activity).apply {
                text = "LOG"
                setTextColor(Color.WHITE)
                setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f)
                typeface = Typeface.MONOSPACE
                gravity = Gravity.CENTER
                setPadding(
                    (10 * density).toInt(),
                    (5 * density).toInt(),
                    (10 * density).toInt(),
                    (5 * density).toInt(),
                )
                background = makePillBg(
                    Color.argb(180, 18, 24, 38),
                    Color.argb(200, 94, 129, 172),
                    density,
                )
                alpha = 0.88f
                setOnClickListener {
                    runCatching {
                        activity.startActivity(Intent(activity, DebugLogActivity::class.java))
                    }
                }
            }.also { logButton = it }

            val pw = PopupWindow(
                btn,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                false,
            ).apply {
                isTouchable = true
                isFocusable = false
                isOutsideTouchable = false
                isClippingEnabled = false
                setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            }
            runCatching {
                pw.showAtLocation(
                    decor,
                    Gravity.TOP or Gravity.END,
                    (10 * density).toInt(),
                    (8 * density).toInt(),
                )
                popup = pw
                startPolling()
            }
        }
    }

    private fun dismissPopup() {
        val pw = popup ?: return
        popup = null
        runCatching {
            if (pw.isShowing) pw.dismiss()
        }
    }

    private fun startPolling() {
        pollJob?.cancel()
        pollJob = scope.launch(Dispatchers.IO) {
            val logFile = File(activity.filesDir, LOG_FILE_NAME)
            while (isActive) {
                val (errors, warns) = countSeverities(logFile)
                withContext(Dispatchers.Main) {
                    val btn = logButton ?: return@withContext
                    val density = activity.resources.displayMetrics.density
                    when {
                        errors > 0 -> {
                            btn.text = "LOG E:$errors"
                            btn.background = makePillBg(
                                Color.argb(220, 120, 22, 28),
                                Color.rgb(255, 107, 107),
                                density,
                            )
                        }
                        warns > 0 -> {
                            btn.text = "LOG W:$warns"
                            btn.background = makePillBg(
                                Color.argb(215, 110, 74, 12),
                                Color.rgb(255, 209, 102),
                                density,
                            )
                        }
                        else -> {
                            btn.text = "LOG"
                            btn.background = makePillBg(
                                Color.argb(180, 18, 24, 38),
                                Color.argb(200, 94, 129, 172),
                                density,
                            )
                        }
                    }
                }
                delay(2500L)
            }
        }
    }

    private fun countSeverities(file: File): Pair<Int, Int> {
        if (!file.exists()) return 0 to 0
        var errors = 0
        var warns = 0
        runCatching {
            file.useLines { lines ->
                for (line in lines) {
                    if (line.contains("[ERROR]")) errors++
                    else if (line.contains("[WARN]")) warns++
                }
            }
        }
        return errors to warns
    }

    private fun makePillBg(fill: Int, stroke: Int, density: Float): GradientDrawable =
        GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = 12f * density
            setColor(fill)
            setStroke((1f * density).toInt().coerceAtLeast(1), stroke)
        }

    companion object {
        const val LOG_FILE_NAME = "debug_logs.txt"
        const val VALIDATION_PREF_FILE_NAME = "vulkan_validation.cfg"
    }
}
