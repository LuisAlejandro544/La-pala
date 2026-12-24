package com.golpedelapala.game

import android.app.Activity
import kotlinx.coroutines.CoroutineScope

/**
 * Stub vacío para el APK Release: garantiza cero código de depuración,
 * cero botones extra y cero capas de validación Khronos en producción.
 */
@Suppress("UNUSED_PARAMETER")
class DebugHooks(
    activity: Activity,
    scope: CoroutineScope,
) {
    fun attach() = Unit
    fun onResume() = Unit
    fun onPause() = Unit
    fun dispose() = Unit
}
