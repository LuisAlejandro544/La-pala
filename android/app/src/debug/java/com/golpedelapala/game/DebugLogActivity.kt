package com.golpedelapala.game

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.style.ForegroundColorSpan
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.Button
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast
import androidx.core.content.FileProvider
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File

/**
 * Pantalla dedicada de diagnóstico (solo APK Debug).
 * Muestra todos los registros del motor Rust y de Khronos Vulkan Validation Layers
 * (`ERROR`, `WARN`, `INFO`), permite filtrar por severidad/origen, activar o desactivar
 * la capa de validación para el próximo inicio, copiar al portapapeles o compartir un `.txt`.
 * Toda lectura y escritura de archivos ocurre en corrutinas fuera del hilo principal (`Dispatchers.IO`).
 */
class DebugLogActivity : Activity() {
    private enum class Filter(val label: String) {
        ALL("TODO"),
        ERROR("ERROR"),
        WARN("WARN"),
        INFO("INFO"),
        VULKAN("VULKAN"),
    }

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private var activeFilter: Filter = Filter.ALL
    private var cachedLines: List<String> = emptyList()
    private val filterButtons = mutableMapOf<Filter, Button>()

    private lateinit var statsView: TextView
    private lateinit var logTextView: TextView
    private lateinit var logScrollView: ScrollView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        hideSystemBars()
        setContentView(buildLayout())
        loadLogsAsync(scrollToBottom = true)
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) hideSystemBars()
    }

    override fun onDestroy() {
        scope.cancel()
        super.onDestroy()
    }

    private fun hideSystemBars() {
        val attrs = window.attributes
        attrs.layoutInDisplayCutoutMode =
            WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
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

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    private fun buttonBg(fill: Int, stroke: Int): GradientDrawable =
        GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = dp(6).toFloat()
            setColor(fill)
            setStroke(dp(1).coerceAtLeast(1), stroke)
        }

    private fun buildLayout(): View {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(Color.rgb(10, 14, 22))
            setPadding(dp(12), dp(8), dp(12), dp(8))
        }

        // Cabecera
        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val title = TextView(this).apply {
            text = "Registros Vulkan & Motor (Debug)"
            setTextColor(Color.rgb(235, 242, 255))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 15f)
            typeface = Typeface.DEFAULT_BOLD
            layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
        }
        statsView = TextView(this).apply {
            text = "E:0  W:0  I:0"
            setTextColor(Color.rgb(180, 198, 224))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f)
            typeface = Typeface.MONOSPACE
            setPadding(dp(8), 0, dp(12), 0)
        }
        val backBtn = makeActionButton("VOLVER", Color.rgb(42, 54, 78), Color.rgb(120, 146, 184)) {
            finish()
        }
        header.addView(title)
        header.addView(statsView)
        header.addView(backBtn)
        root.addView(header)

        // Barra de filtros y acciones
        val controlsScroll = HorizontalScrollView(this).apply {
            isHorizontalScrollBarEnabled = false
            setPadding(0, dp(6), 0, dp(6))
        }
        val controls = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        for (filter in Filter.values()) {
            val btn = makeActionButton(filter.label, Color.rgb(22, 30, 46), Color.rgb(70, 92, 122)) {
                activeFilter = filter
                updateFilterStyles()
                renderFilteredLogs(scrollToBottom = true)
            }
            filterButtons[filter] = btn
            controls.addView(btn, spacedParams())
        }
        updateFilterStyles()

        val divider = View(this).apply {
            setBackgroundColor(Color.rgb(45, 58, 82))
            layoutParams = LinearLayout.LayoutParams(dp(1), dp(24)).apply {
                leftMargin = dp(4)
                rightMargin = dp(8)
            }
        }
        controls.addView(divider)

        val valSwitch = Switch(this).apply {
            text = "Khronos "
            setTextColor(Color.rgb(210, 224, 246))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f)
            isChecked = readValidationPref()
            setOnCheckedChangeListener { _, isChecked ->
                writeValidationPrefAsync(isChecked)
            }
        }
        controls.addView(valSwitch, spacedParams())

        controls.addView(
            makeActionButton("ACTUALIZAR", Color.rgb(28, 56, 84), Color.rgb(92, 158, 220)) {
                loadLogsAsync(scrollToBottom = true)
            },
            spacedParams(),
        )
        controls.addView(
            makeActionButton("COPIAR", Color.rgb(34, 68, 58), Color.rgb(92, 198, 154)) {
                copyVisibleLogs()
            },
            spacedParams(),
        )
        controls.addView(
            makeActionButton("COMPARTIR .TXT", Color.rgb(66, 52, 88), Color.rgb(168, 134, 224)) {
                shareLogFileAsync()
            },
            spacedParams(),
        )
        controls.addView(
            makeActionButton("LIMPIAR", Color.rgb(96, 30, 34), Color.rgb(220, 96, 96)) {
                clearLogsAsync()
            },
            spacedParams(),
        )
        controlsScroll.addView(controls)
        root.addView(controlsScroll)

        // Visor de texto desplazable
        val consoleBox = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = buttonBg(Color.rgb(6, 9, 14), Color.rgb(38, 48, 66))
            setPadding(dp(8), dp(6), dp(8), dp(6))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                0,
                1f,
            )
        }
        logScrollView = ScrollView(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            )
        }
        logTextView = TextView(this).apply {
            setTextColor(Color.rgb(203, 213, 225))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f)
            typeface = Typeface.MONOSPACE
            setTextIsSelectable(true)
            setLineSpacing(dp(2).toFloat(), 1.0f)
        }
        logScrollView.addView(logTextView)
        consoleBox.addView(logScrollView)
        root.addView(consoleBox)

        return root
    }

    private fun spacedParams(): LinearLayout.LayoutParams =
        LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT,
            ViewGroup.LayoutParams.WRAP_CONTENT,
        ).apply {
            rightMargin = dp(6)
        }

    private fun makeActionButton(
        label: String,
        fill: Int,
        stroke: Int,
        onClick: () -> Unit,
    ): Button =
        Button(this).apply {
            text = label
            isAllCaps = false
            setTextColor(Color.WHITE)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f)
            typeface = Typeface.DEFAULT_BOLD
            minHeight = 0
            minimumHeight = 0
            minWidth = 0
            minimumWidth = 0
            setPadding(dp(10), dp(6), dp(10), dp(6))
            background = buttonBg(fill, stroke)
            setOnClickListener { onClick() }
        }

    private fun updateFilterStyles() {
        for ((filter, btn) in filterButtons) {
            if (filter == activeFilter) {
                btn.background = buttonBg(Color.rgb(52, 88, 146), Color.rgb(125, 185, 255))
            } else {
                btn.background = buttonBg(Color.rgb(22, 30, 46), Color.rgb(70, 92, 122))
            }
        }
    }

    private fun loadLogsAsync(scrollToBottom: Boolean) {
        scope.launch {
            val lines = withContext(Dispatchers.IO) {
                val file = File(filesDir, DebugHooks.LOG_FILE_NAME)
                if (!file.exists()) {
                    emptyList()
                } else {
                    runCatching { file.readLines() }.getOrDefault(emptyList())
                }
            }
            cachedLines = lines
            renderFilteredLogs(scrollToBottom)
        }
    }

    private fun filteredLines(): List<String> = when (activeFilter) {
        Filter.ALL -> cachedLines
        Filter.ERROR -> cachedLines.filter { it.contains("[ERROR]") }
        Filter.WARN -> cachedLines.filter { it.contains("[WARN]") }
        Filter.INFO -> cachedLines.filter { it.contains("[INFO]") }
        Filter.VULKAN -> cachedLines.filter {
            it.contains("[VulkanValidation]", ignoreCase = true) ||
                it.contains("vulkan", ignoreCase = true) ||
                it.contains("KHRONOS", ignoreCase = true)
        }
    }

    private fun renderFilteredLogs(scrollToBottom: Boolean) {
        var errors = 0
        var warns = 0
        var infos = 0
        for (line in cachedLines) {
            when {
                line.contains("[ERROR]") -> errors++
                line.contains("[WARN]") -> warns++
                line.contains("[INFO]") -> infos++
            }
        }
        statsView.text = "E:$errors  W:$warns  I:$infos"

        val shown = filteredLines()
        if (shown.isEmpty()) {
            logTextView.text = "(Sin registros para este filtro en ${DebugHooks.LOG_FILE_NAME})"
            return
        }
        val sb = SpannableStringBuilder()
        for (line in shown) {
            val start = sb.length
            sb.append(line).append('\n')
            val color = when {
                line.contains("[ERROR]") -> Color.rgb(255, 107, 107)
                line.contains("[WARN]") -> Color.rgb(255, 209, 102)
                line.contains("VulkanValidation") -> Color.rgb(125, 211, 252)
                else -> Color.rgb(203, 213, 225)
            }
            sb.setSpan(
                ForegroundColorSpan(color),
                start,
                sb.length,
                Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
            )
        }
        logTextView.text = sb
        if (scrollToBottom) {
            logScrollView.post { logScrollView.fullScroll(View.FOCUS_DOWN) }
        }
    }

    private fun copyVisibleLogs() {
        val text = filteredLines().joinToString("\n")
        if (text.isBlank()) {
            Toast.makeText(this, "No hay registros para copiar.", Toast.LENGTH_SHORT).show()
            return
        }
        val cm = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        cm.setPrimaryClip(ClipData.newPlainText("La pala Debug Logs", text))
        Toast.makeText(this, "Registros copiados al portapapeles.", Toast.LENGTH_SHORT).show()
    }

    private fun shareLogFileAsync() {
        scope.launch {
            val exportFile = withContext(Dispatchers.IO) {
                runCatching {
                    val dir = File(cacheDir, "debug_logs").apply { mkdirs() }
                    val out = File(dir, "la_pala_debug_logs.txt")
                    val text = filteredLines().joinToString("\n")
                    out.writeText(text.ifBlank { "(Sin registros)\n" })
                    out
                }.getOrNull()
            }
            if (exportFile == null) {
                Toast.makeText(this@DebugLogActivity, "No se pudo preparar el archivo.", Toast.LENGTH_SHORT).show()
                return@launch
            }
            runCatching {
                val uri = FileProvider.getUriForFile(
                    this@DebugLogActivity,
                    "$packageName.fileprovider",
                    exportFile,
                )
                val share = Intent(Intent.ACTION_SEND).apply {
                    type = "text/plain"
                    putExtra(Intent.EXTRA_SUBJECT, "La pala - Registros Debug Vulkan")
                    putExtra(Intent.EXTRA_STREAM, uri)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                startActivity(Intent.createChooser(share, "Compartir registros Debug"))
            }.onFailure {
                Toast.makeText(this@DebugLogActivity, "Error compartiendo archivo: ${it.message}", Toast.LENGTH_SHORT).show()
            }
        }
    }

    private fun clearLogsAsync() {
        scope.launch {
            withContext(Dispatchers.IO) {
                runCatching {
                    File(filesDir, DebugHooks.LOG_FILE_NAME).writeText("")
                }
            }
            cachedLines = emptyList()
            renderFilteredLogs(scrollToBottom = false)
            Toast.makeText(this@DebugLogActivity, "Registros limpiados.", Toast.LENGTH_SHORT).show()
        }
    }

    private fun readValidationPref(): Boolean {
        val pref = File(filesDir, DebugHooks.VALIDATION_PREF_FILE_NAME)
        if (!pref.exists()) return true
        val raw = runCatching { pref.readText().trim().lowercase() }.getOrDefault("1")
        return raw !in setOf("0", "false", "off", "no")
    }

    private fun writeValidationPrefAsync(enabled: Boolean) {
        scope.launch {
            withContext(Dispatchers.IO) {
                runCatching {
                    File(filesDir, DebugHooks.VALIDATION_PREF_FILE_NAME).writeText(if (enabled) "1" else "0")
                }
            }
            val msg = if (enabled) {
                "Khronos Validation activado. Reinicia la app para aplicarlo."
            } else {
                "Khronos Validation desactivado. Reinicia la app para aplicarlo."
            }
            Toast.makeText(this@DebugLogActivity, msg, Toast.LENGTH_SHORT).show()
        }
    }
}
