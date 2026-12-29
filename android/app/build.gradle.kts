// Configuración Gradle del APK Android exclusivamente de 64 bits (arm64-v8a)
// para distribución directa (Uptodown / APK de terceros, sin dependencias de Google Play).
// Usa Gradle 9.9.4 + AGP 9.5.0 (Kotlin integrado nativamente) y minSdk = 29 (Vulkan 1.1).

plugins {
    id("com.android.application")
}

// Lee la firma compartida (debug y release) desde variables de entorno o propiedades Gradle.
val keystorePath = System.getenv("KEYSTORE_FILE")?.takeIf { it.isNotBlank() }
    ?: (project.findProperty("KEYSTORE_FILE") as String?)?.takeIf { it.isNotBlank() }
val keystorePassword = System.getenv("KEYSTORE_PASSWORD")?.takeIf { it.isNotBlank() }
    ?: (project.findProperty("KEYSTORE_PASSWORD") as String?)?.takeIf { it.isNotBlank() }
val keystoreAlias = System.getenv("KEY_ALIAS")?.takeIf { it.isNotBlank() }
    ?: (project.findProperty("KEY_ALIAS") as String?)?.takeIf { it.isNotBlank() }
val keystoreKeyPassword = System.getenv("KEY_PASSWORD")?.takeIf { it.isNotBlank() }
    ?: (project.findProperty("KEY_PASSWORD") as String?)?.takeIf { it.isNotBlank() }
val releaseKeystoreFile = keystorePath?.let { file(it) }
val hasSharedSigning = releaseKeystoreFile != null
    && releaseKeystoreFile.exists()
    && keystorePassword != null
    && keystoreAlias != null
    && keystoreKeyPassword != null

val appVersionName = System.getenv("APP_VERSION_NAME")?.takeIf { it.isNotBlank() } ?: "1.0.0"
val appVersionCode = System.getenv("APP_VERSION_CODE")?.toIntOrNull()?.coerceAtLeast(1) ?: 1

android {
    namespace = "com.golpedelapala.game"
    compileSdk = 35
    ndkVersion = "28.0.13004108"

    defaultConfig {
        applicationId = "com.golpedelapala.game"
        minSdk = 29
        targetSdk = 35
        versionCode = appVersionCode
        versionName = appVersionName

        // EXCLUSIVO 64 bits: no se empaquetan librerías de 32 bits.
        ndk {
            abiFilters.clear()
            abiFilters.add("arm64-v8a")
        }
    }

    // Excluye activos que solo usan las herramientas de desarrollo en `tools/`
    // (carpeta `textures/` PNG sin comprimir y modelos de inspección `.obj`/`.mtl`)
    // y los `.glb`/`.wav` sueltos que ahora viajan comprimidos en `assets/game_pack.tar.zst`.
    // La carpeta `textures_gpu/` (ASTC/ETC2 KTX1 generada en CI) y `game_pack.tar.zst`
    // SÍ se incluyen en el APK sin recomprimir el `.zst`.
    androidResources {
        ignoreAssetsPattern =
            "!.svn:!.git:!.ds_store:!*.scc:.*:!CVS:!thumbs.db:!picasa.ini:!*~:!<dir>textures:!*.obj:!*.mtl:!*.glb:!*.wav:!*.ogg"
        noCompress += "zst"
    }

    signingConfigs {
        if (hasSharedSigning) {
            create("sharedRelease") {
                storeFile = releaseKeystoreFile
                storePassword = keystorePassword
                keyAlias = keystoreAlias
                keyPassword = keystoreKeyPassword
            }
        }
    }

    buildTypes {
        getByName("debug") {
            // Usa exactamente la misma firma que release cuando los secrets están disponibles.
            if (hasSharedSigning) {
                signingConfig = signingConfigs.getByName("sharedRelease")
            }
        }
        getByName("release") {
            isMinifyEnabled = false
            if (hasSharedSigning) {
                signingConfig = signingConfigs.getByName("sharedRelease")
            }
        }
    }

    sourceSets {
        getByName("main") {
            // Reutiliza directamente los modelos .glb, audios, scripts Lua 5.5.1, SVG 2 y .txt
            assets.srcDirs("../../assets")
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

kotlin {
    jvmToolchain(17)
}

dependencies {
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
    // Cliente HTTP robusto (Apache-2.0) para consultar y descargar Releases desde GitHub.
    implementation("com.squareup.okhttp3:okhttp:4.12.0")
    // FileProvider seguro (Apache-2.0) para instalar el APK descargado en Android 10+.
    implementation("androidx.core:core:1.15.0")
}
