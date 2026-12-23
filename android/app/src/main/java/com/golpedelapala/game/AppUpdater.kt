package com.golpedelapala.game

import android.app.Activity
import android.app.AlertDialog
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.util.TypedValue
import android.view.Gravity
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import androidx.core.content.FileProvider
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okhttp3.Call
import okhttp3.OkHttpClient
import okhttp3.Request
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.util.Locale
import java.util.concurrent.TimeUnit

/**
 * Datos de una nueva versión disponible en GitHub Releases.
 */
data class UpdateInfo(
    val tagName: String,
    val versionName: String,
    val title: String,
    val notes: String,
    val apkName: String,
    val apkUrl: String,
    val apkSizeBytes: Long,
    val releasePageUrl: String,
)

/**
 * Comprueba automáticamente actualizaciones en GitHub Releases de "La pala",
 * descarga el APK dentro de la propia app usando corrutinas (Dispatchers.IO)
 * con barra de progreso real e inicia la instalación segura vía FileProvider.
 *
 * No usa servicios de terceros ni bloquea el hilo principal ni el motor Vulkan.
 */
class AppUpdater(
    private val activity: Activity,
    private val scope: CoroutineScope,
    private val onOverlayDismissed: () -> Unit,
) {
    private val apiClient: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(20, TimeUnit.SECONDS)
        .followRedirects(true)
        .followSslRedirects(true)
        .build()

    private val downloadClient: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(15, TimeUnit.SECONDS)
        .readTimeout(60, TimeUnit.SECONDS)
        .followRedirects(true)
        .followSslRedirects(true)
        .build()

    private var checkJob: Job? = null
    private var downloadJob: Job? = null
    private var activeCall: Call? = null
    private var activeDialog: AlertDialog? = null
    private var pendingInstallFile: File? = null
    private var checkedOnce = false
    @Volatile
    private var userCancelled = false

    /**
     * Lanza la verificación de actualización una sola vez por sesión de Activity.
     * Si el dispositivo está sin conexión o la API falla, se omite en silencio
     * para no interrumpir la partida.
     */
    fun checkForUpdateOnce() {
        if (checkedOnce) return
        checkedOnce = true

        checkJob = scope.launch {
            val installedVersion = readInstalledVersionName()
            val update = withContext(Dispatchers.IO) {
                fetchLatestUpdateIfNewer(installedVersion)
            }
            if (update == null) {
                withContext(Dispatchers.IO) { cleanupOldApks() }
                return@launch
            }
            withContext(Dispatchers.Main) {
                showUpdateAvailableDialog(installedVersion, update)
            }
        }
    }

    /**
     * Si el usuario volvió de los ajustes tras conceder permiso para instalar
     * APKs desde esta app, continúa automáticamente la instalación pendiente.
     */
    fun onResume() {
        val apk = pendingInstallFile ?: return
        if (!apk.exists()) {
            pendingInstallFile = null
            return
        }
        if (activity.packageManager.canRequestPackageInstalls()) {
            pendingInstallFile = null
            launchPackageInstaller(apk)
        }
    }

    /**
     * Cancela tareas y cierra diálogos abiertos al destruir la Activity.
     */
    fun dispose() {
        checkJob?.cancel()
        downloadJob?.cancel()
        activeCall?.cancel()
        activeCall = null
        dismissActiveDialog()
    }

    private fun readInstalledVersionName(): String {
        return try {
            val pkgInfo = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                activity.packageManager.getPackageInfo(
                    activity.packageName,
                    PackageManager.PackageInfoFlags.of(0L),
                )
            } else {
                @Suppress("DEPRECATION")
                activity.packageManager.getPackageInfo(activity.packageName, 0)
            }
            pkgInfo.versionName ?: "1.0.0"
        } catch (_: Exception) {
            "1.0.0"
        }
    }

    private fun fetchLatestUpdateIfNewer(installedVersion: String): UpdateInfo? {
        return try {
            val req = Request.Builder()
                .url(LATEST_RELEASE_API)
                .header("Accept", "application/vnd.github+json")
                .header("User-Agent", USER_AGENT)
                .build()
            apiClient.newCall(req).execute().use { response ->
                if (!response.isSuccessful) return null
                val body = response.body?.string() ?: return null
                val json = JSONObject(body)
                if (json.optBoolean("draft", false)) return null

                val tagName = json.optString("tag_name", "").trim()
                if (tagName.isEmpty()) return null
                val normalizedCandidate = extractVersionLabel(tagName)
                if (!isNewerVersion(installedVersion, normalizedCandidate)) {
                    return null
                }

                val assets = json.optJSONArray("assets") ?: return null
                var chosenName = ""
                var chosenUrl = ""
                var chosenSize = 0L
                var chosenPriority = -1

                for (i in 0 until assets.length()) {
                    val asset = assets.optJSONObject(i) ?: continue
                    val name = asset.optString("name", "")
                    val url = asset.optString("browser_download_url", "")
                    if (!name.lowercase(Locale.ROOT).endsWith(".apk")) continue
                    if (!isTrustedDownloadUrl(url)) continue

                    val low = name.lowercase(Locale.ROOT)
                    val priority = when {
                        low.contains("arm64") && low.contains("release") -> 3
                        low.contains("arm64") -> 2
                        low.contains("release") -> 1
                        low.contains("debug") -> 0
                        else -> 1
                    }
                    if (priority > chosenPriority) {
                        chosenPriority = priority
                        chosenName = name
                        chosenUrl = url
                        chosenSize = asset.optLong("size", 0L)
                    }
                }
                if (chosenUrl.isEmpty()) return null

                val title = json.optString("name", "La pala $tagName").trim()
                val rawNotes = json.optString("body", "").trim()
                val compactNotes = rawNotes
                    .replace(Regex("(?m)^#+\\s*"), "")
                    .replace("\r\n", "\n")
                    .take(360)
                    .trim()
                val htmlUrl = json.optString("html_url", RELEASES_PAGE_FALLBACK)

                UpdateInfo(
                    tagName = tagName,
                    versionName = normalizedCandidate,
                    title = if (title.isNotEmpty()) title else "La pala $tagName",
                    notes = compactNotes,
                    apkName = chosenName,
                    apkUrl = chosenUrl,
                    apkSizeBytes = chosenSize,
                    releasePageUrl = htmlUrl,
                )
            }
        } catch (_: Exception) {
            null
        }
    }

    private fun showUpdateAvailableDialog(installedVersion: String, update: UpdateInfo) {
        if (!canShowDialog()) return
        dismissActiveDialog()

        val sizeLabel = if (update.apkSizeBytes > 0L) {
            String.format(Locale.US, "%.1f MB", update.apkSizeBytes / (1024.0 * 1024.0))
        } else {
            "desconocido"
        }

        val message = buildString {
            append("Hay una nueva versión disponible.\n\n")
            append("Versión instalada: v").append(extractVersionLabel(installedVersion)).append('\n')
            append("Nueva versión: ").append(update.tagName).append('\n')
            append("Tamaño aproximado: ").append(sizeLabel)
            if (update.notes.isNotEmpty()) {
                append("\n\nNovedades:\n").append(update.notes)
            }
        }

        val dialog = buildStyledDialog(
            title = "¡Actualización disponible!",
            message = message,
        )
            .setCancelable(true)
            .setPositiveButton("Descargar e instalar") { _, _ ->
                startDownload(update)
            }
            .setNegativeButton("Más tarde") { d, _ ->
                d.dismiss()
                onOverlayDismissed()
            }
            .setOnCancelListener {
                onOverlayDismissed()
            }
            .create()

        activeDialog = dialog
        dialog.show()
        applyDarkAmberFrame(dialog)
    }

    private fun startDownload(update: UpdateInfo) {
        if (!canShowDialog()) return
        dismissActiveDialog()

        val pad = dp(18)
        val container = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, dp(10), pad, dp(8))
        }
        val statusText = TextView(activity).apply {
            setTextColor(Color.parseColor("#F4ECE2"))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
            text = "Conectando con GitHub Releases…"
        }
        val progressBar = ProgressBar(activity, null, android.R.attr.progressBarStyleHorizontal).apply {
            isIndeterminate = update.apkSizeBytes <= 0L
            max = 100
            progress = 0
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            ).apply {
                topMargin = dp(14)
                bottomMargin = dp(6)
            }
        }
        val detailText = TextView(activity).apply {
            setTextColor(Color.parseColor("#E5A952"))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f)
            gravity = Gravity.END
            text = if (update.apkSizeBytes > 0L) "0 %" else "Descargando…"
        }
        container.addView(statusText)
        container.addView(progressBar)
        container.addView(detailText)

        userCancelled = false
        val dialog = buildStyledDialog(title = "Descargando ${update.tagName}")
            .setView(container)
            .setCancelable(false)
            .setNegativeButton("Cancelar") { _, _ ->
                userCancelled = true
                downloadJob?.cancel()
                activeCall?.cancel()
                onOverlayDismissed()
            }
            .create()

        activeDialog = dialog
        dialog.show()
        applyDarkAmberFrame(dialog)

        downloadJob = scope.launch {
            try {
                val downloadedApk = withContext(Dispatchers.IO) {
                    downloadApkToCache(update) { downloaded, total ->
                        activity.runOnUiThread {
                            if (!canShowDialog() || userCancelled) return@runOnUiThread
                            if (total > 0L) {
                                val pct = ((downloaded * 100L) / total).toInt().coerceIn(0, 100)
                                progressBar.isIndeterminate = false
                                progressBar.progress = pct
                                statusText.text = String.format(
                                    Locale.US,
                                    "%.1f MB / %.1f MB",
                                    downloaded / (1024.0 * 1024.0),
                                    total / (1024.0 * 1024.0),
                                )
                                detailText.text = "$pct %"
                            } else {
                                progressBar.isIndeterminate = true
                                statusText.text = String.format(
                                    Locale.US,
                                    "%.1f MB descargados…",
                                    downloaded / (1024.0 * 1024.0),
                                )
                            }
                        }
                    }
                }
                if (userCancelled) {
                    withContext(NonCancellable + Dispatchers.IO) { cleanupPartialApk() }
                    return@launch
                }
                withContext(Dispatchers.Main) {
                    dismissActiveDialog()
                    onOverlayDismissed()
                    requestInstallWithPermission(downloadedApk)
                }
            } catch (_: CancellationException) {
                withContext(NonCancellable + Dispatchers.IO) { cleanupPartialApk() }
            } catch (e: Exception) {
                withContext(NonCancellable + Dispatchers.IO) { cleanupPartialApk() }
                if (!userCancelled) {
                    withContext(Dispatchers.Main) {
                        showErrorDialog(
                            update = update,
                            message = "No se pudo completar la descarga (${e.message ?: "error de red"}).",
                        )
                    }
                }
            } finally {
                activeCall = null
            }
        }
    }

    private suspend fun downloadApkToCache(
        update: UpdateInfo,
        onProgress: (downloadedBytes: Long, totalBytes: Long) -> Unit,
    ): File {
        if (!isTrustedDownloadUrl(update.apkUrl)) {
            throw SecurityException("Origen de descarga no permitido")
        }

        val updatesDir = File(activity.cacheDir, UPDATES_DIR_NAME)
        if (!updatesDir.exists()) updatesDir.mkdirs()

        val partFile = File(updatesDir, PART_APK_NAME)
        val finalFile = File(updatesDir, FINAL_APK_NAME)
        if (partFile.exists()) partFile.delete()
        if (finalFile.exists()) finalFile.delete()

        val request = Request.Builder()
            .url(update.apkUrl)
            .header("User-Agent", USER_AGENT)
            .build()

        val call = downloadClient.newCall(request)
        activeCall = call
        call.execute().use { response ->
            if (!response.isSuccessful) {
                throw IllegalStateException("HTTP ${response.code}")
            }
            val finalUrl = response.request.url.toString()
            if (!isTrustedDownloadUrl(finalUrl)) {
                throw SecurityException("Redirección no permitida")
            }
            val body = response.body ?: throw IllegalStateException("Respuesta vacía")
            val total = if (body.contentLength() > 0L) body.contentLength() else update.apkSizeBytes

            var downloaded = 0L
            var lastReportMs = 0L
            val buffer = ByteArray(16 * 1024)
            body.byteStream().use { input ->
                FileOutputStream(partFile).use { output ->
                    while (true) {
                        currentCoroutineContext().ensureActive()
                        val read = input.read(buffer)
                        if (read == -1) break
                        output.write(buffer, 0, read)
                        downloaded += read
                        val now = System.currentTimeMillis()
                        if (now - lastReportMs >= 80L || (total > 0L && downloaded >= total)) {
                            lastReportMs = now
                            onProgress(downloaded, total)
                        }
                    }
                    output.flush()
                }
            }

            if (downloaded < 4096L || !hasZipMagicHeader(partFile)) {
                partFile.delete()
                throw IllegalStateException("El archivo descargado no es un APK válido")
            }
            if (update.apkSizeBytes > 0L && downloaded != update.apkSizeBytes) {
                partFile.delete()
                throw IllegalStateException("Descarga incompleta")
            }
            if (!partFile.renameTo(finalFile)) {
                partFile.copyTo(finalFile, overwrite = true)
                partFile.delete()
            }
        }
        return finalFile
    }

    private fun requestInstallWithPermission(apkFile: File) {
        if (!activity.packageManager.canRequestPackageInstalls()) {
            pendingInstallFile = apkFile
            showUnknownSourcesDialog()
            return
        }
        launchPackageInstaller(apkFile)
    }

    private fun showUnknownSourcesDialog() {
        if (!canShowDialog()) return
        dismissActiveDialog()

        val dialog = buildStyledDialog(
            title = "Permiso para instalar",
            message = "Para instalar la actualización desde la app, activa \"Permitir de esta fuente\" para La pala y vuelve atrás. La instalación continuará automáticamente.",
        )
            .setCancelable(true)
            .setPositiveButton("Abrir ajustes") { _, _ ->
                try {
                    val intent = Intent(
                        Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                        Uri.parse("package:${activity.packageName}"),
                    )
                    activity.startActivity(intent)
                } catch (_: ActivityNotFoundException) {
                    onOverlayDismissed()
                }
            }
            .setNegativeButton("Cancelar") { d, _ ->
                pendingInstallFile = null
                d.dismiss()
                onOverlayDismissed()
            }
            .setOnCancelListener {
                onOverlayDismissed()
            }
            .create()

        activeDialog = dialog
        dialog.show()
        applyDarkAmberFrame(dialog)
    }

    private fun launchPackageInstaller(apkFile: File) {
        try {
            val uri = FileProvider.getUriForFile(
                activity,
                "${activity.packageName}.fileprovider",
                apkFile,
            )
            val installIntent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, APK_MIME_TYPE)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            activity.startActivity(installIntent)
        } catch (e: Exception) {
            showSimpleMessage(
                title = "No se pudo abrir el instalador",
                message = "Error al iniciar la instalación: ${e.message ?: "desconocido"}.",
            )
        }
    }

    private fun showErrorDialog(update: UpdateInfo, message: String) {
        if (!canShowDialog()) return
        dismissActiveDialog()

        val dialog = buildStyledDialog(
            title = "Error al descargar",
            message = message,
        )
            .setCancelable(true)
            .setPositiveButton("Reintentar") { _, _ ->
                startDownload(update)
            }
            .setNegativeButton("Cerrar") { d, _ ->
                d.dismiss()
                onOverlayDismissed()
            }
            .setOnCancelListener {
                onOverlayDismissed()
            }
            .create()

        activeDialog = dialog
        dialog.show()
        applyDarkAmberFrame(dialog)
    }

    private fun showSimpleMessage(title: String, message: String) {
        if (!canShowDialog()) return
        dismissActiveDialog()

        val dialog = buildStyledDialog(title = title, message = message)
            .setCancelable(true)
            .setPositiveButton("Entendido") { d, _ ->
                d.dismiss()
                onOverlayDismissed()
            }
            .setOnCancelListener {
                onOverlayDismissed()
            }
            .create()

        activeDialog = dialog
        dialog.show()
        applyDarkAmberFrame(dialog)
    }

    private fun buildStyledDialog(title: String, message: String? = null): AlertDialog.Builder {
        val builder = AlertDialog.Builder(activity, android.R.style.Theme_DeviceDefault_Dialog_Alert)
            .setTitle(title)
        if (message != null) {
            builder.setMessage(message)
        }
        return builder
    }

    private fun applyDarkAmberFrame(dialog: AlertDialog) {
        val frame = GradientDrawable().apply {
            setColor(Color.parseColor("#18120D"))
            setStroke(dp(2), Color.parseColor("#C98C3D"))
            cornerRadius = dp(12).toFloat()
        }
        dialog.window?.setBackgroundDrawable(frame)
        dialog.findViewById<TextView>(android.R.id.message)?.setTextColor(Color.parseColor("#F4ECE2"))
        dialog.getButton(AlertDialog.BUTTON_POSITIVE)?.setTextColor(Color.parseColor("#F0B85A"))
        dialog.getButton(AlertDialog.BUTTON_NEGATIVE)?.setTextColor(Color.parseColor("#B8AA9B"))
    }

    private fun cleanupPartialApk() {
        val part = File(File(activity.cacheDir, UPDATES_DIR_NAME), PART_APK_NAME)
        if (part.exists()) part.delete()
    }

    private fun cleanupOldApks() {
        val dir = File(activity.cacheDir, UPDATES_DIR_NAME)
        if (!dir.exists()) return
        dir.listFiles()?.forEach { file ->
            if (file.name.endsWith(".apk") || file.name.endsWith(".part")) {
                file.delete()
            }
        }
    }

    private fun hasZipMagicHeader(file: File): Boolean {
        return try {
            file.inputStream().use { input ->
                val header = ByteArray(4)
                val read = input.read(header)
                read == 4 &&
                    header[0] == 0x50.toByte() &&
                    header[1] == 0x4B.toByte() &&
                    header[2] == 0x03.toByte() &&
                    header[3] == 0x04.toByte()
            }
        } catch (_: Exception) {
            false
        }
    }

    private fun canShowDialog(): Boolean {
        return !activity.isFinishing && !activity.isDestroyed
    }

    private fun dismissActiveDialog() {
        try {
            activeDialog?.dismiss()
        } catch (_: Exception) {
            // La ventana pudo cerrarse antes al cambiar el ciclo de vida.
        }
        activeDialog = null
    }

    private fun dp(value: Int): Int {
        return TypedValue.applyDimension(
            TypedValue.COMPLEX_UNIT_DIP,
            value.toFloat(),
            activity.resources.displayMetrics,
        ).toInt()
    }

    companion object {
        private const val REPO_OWNER = "LuisAlejandro544"
        private const val REPO_NAME = "La-pala"
        private const val LATEST_RELEASE_API =
            "https://api.github.com/repos/$REPO_OWNER/$REPO_NAME/releases/latest"
        private const val RELEASES_PAGE_FALLBACK =
            "https://github.com/$REPO_OWNER/$REPO_NAME/releases/latest"
        private const val USER_AGENT = "LaPala-Android-Updater/1.0"
        private const val UPDATES_DIR_NAME = "updates"
        private const val PART_APK_NAME = "la-pala-update.apk.part"
        private const val FINAL_APK_NAME = "la-pala-update.apk"
        private const val APK_MIME_TYPE = "application/vnd.android.package-archive"

        private val VERSION_REGEX =
            Regex("^(?:release[-/])?v?(\\d+(?:\\.\\d+)*)", RegexOption.IGNORE_CASE)

        internal fun extractVersionLabel(raw: String): String {
            val trimmed = raw.trim()
            val match = VERSION_REGEX.find(trimmed)
            return match?.groupValues?.getOrNull(1) ?: trimmed.removePrefix("v").removePrefix("V")
        }

        internal fun parseVersionParts(raw: String): List<Int> {
            val label = extractVersionLabel(raw)
            return label.split('.').mapNotNull { it.toIntOrNull() }
        }

        /**
         * Devuelve true solo cuando `candidate` es estrictamente mayor que `installed`.
         * Normaliza etiquetas como "V1.0" y "1.0.0" como equivalentes (no dispara falsos avisos).
         */
        internal fun isNewerVersion(installed: String, candidate: String): Boolean {
            val a = parseVersionParts(installed)
            val b = parseVersionParts(candidate)
            if (a.isEmpty() || b.isEmpty()) return false
            val maxLen = maxOf(a.size, b.size)
            for (i in 0 until maxLen) {
                val va = a.getOrElse(i) { 0 }
                val vb = b.getOrElse(i) { 0 }
                if (vb > va) return true
                if (vb < va) return false
            }
            return false
        }

        /**
         * Restringe descargas y redirecciones únicamente a dominios HTTPS oficiales de GitHub.
         */
        internal fun isTrustedDownloadUrl(url: String): Boolean {
            val uri = try {
                Uri.parse(url)
            } catch (_: Exception) {
                return false
            }
            if (!"https".equals(uri.scheme, ignoreCase = true)) return false
            val host = uri.host?.lowercase(Locale.ROOT) ?: return false
            return host == "github.com" ||
                host == "objects.githubusercontent.com" ||
                host.endsWith(".githubusercontent.com")
        }
    }
}
