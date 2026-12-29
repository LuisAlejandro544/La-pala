package com.golpedelapala.game

import android.app.NativeActivity
import android.media.AudioManager
import android.os.Bundle
import android.system.Os
import android.view.View
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch

/**
 * Actividad nativa mínima que aloja el motor Rust (`libel_golpe_de_la_pala.so`)
 * compilado exclusivamente para 64 bits (`arm64-v8a`) con Vulkan 1.1 obligatorio.
 * Usa corrutinas fuera del hilo principal para mantener la interfaz inmersiva fluida.
 */
class MainActivity : NativeActivity() {
    private val uiScope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
    private lateinit var updater: AppUpdater
    private lateinit var debugHooks: DebugHooks

    override fun onCreate(savedInstanceState: Bundle?) {
        // Expone el directorio real `cacheDir` de Android ("Memoria caché") al motor Rust
        // antes de que `NativeActivity` lance `android_main`.
        try {
            Os.setenv("LA_PALA_CACHE_DIR", cacheDir.absolutePath, true)
        } catch (_: Exception) {
        }
        super.onCreate(savedInstanceState)
        // Vincula los botones físicos de volumen al canal multimedia para abrir la barra
        // de volumen de Android y subir o bajar el sonido del juego directamente.
        volumeControlStream = AudioManager.STREAM_MUSIC
        hideSystemBarsAsync()
        debugHooks = DebugHooks(this, uiScope)
        debugHooks.attach()
        updater = AppUpdater(
            activity = this,
            scope = uiScope,
            onOverlayDismissed = { hideSystemBarsAsync() },
        )
        updater.checkForUpdateOnce()
    }

    override fun onResume() {
        super.onResume()
        debugHooks.onResume()
        updater.onResume()
    }

    override fun onPause() {
        if (::debugHooks.isInitialized) {
            debugHooks.onPause()
        }
        super.onPause()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) {
            hideSystemBarsAsync()
        }
    }

    private fun hideSystemBarsAsync() {
        uiScope.launch {
            runOnUiThread {
                val attrs = window.attributes
                attrs.layoutInDisplayCutoutMode =
                    android.view.WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
                window.attributes = attrs
                @Suppress("DEPRECATION")
                window.decorView.systemUiVisibility = (
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        or View.SYSTEM_UI_FLAG_FULLSCREEN
                        or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        or View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                )
            }
        }
    }

    override fun onDestroy() {
        if (::debugHooks.isInitialized) {
            debugHooks.dispose()
        }
        if (::updater.isInitialized) {
            updater.dispose()
        }
        uiScope.cancel()
        super.onDestroy()
    }
}
