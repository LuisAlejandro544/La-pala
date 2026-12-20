// Configuración Gradle del APK Android exclusivamente de 64 bits (arm64-v8a)
// para distribución directa (Uptodown / APK de terceros, sin dependencias de Google Play).
// Incluye minSdk = 29 (Android 10) porque garantiza soporte maduro de Vulkan 1.1 en 64 bits.

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.golpedelapala.game"
    compileSdk = 35
    ndkVersion = "28.0.13004108"

    defaultConfig {
        applicationId = "com.golpedelapala.game"
        minSdk = 29
        targetSdk = 35
        versionCode = 1
        versionName = "1.0.0"

        // EXCLUSIVO 64 bits: no se empaquetan librerías de 32 bits.
        ndk {
            abiFilters.clear()
            abiFilters.add("arm64-v8a")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    sourceSets {
        getByName("main") {
            // Reutiliza directamente los modelos .glb, texturas, scripts Lua 5.5.1, SVG 2 y .txt
            assets.srcDirs("../assets")
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}

dependencies {
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
}
