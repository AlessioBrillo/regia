import java.util.Properties

plugins {
    id("com.android.application")
    id("kotlin-android")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "it.regia.regia"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        // flutter_local_notifications schedules with java.time on old Android versions.
        isCoreLibraryDesugaringEnabled = true
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = JavaVersion.VERSION_17.toString()
    }

    defaultConfig {
        applicationId = "it.regia.regia"
        // libregia_mobile.so is linked against API 26 (scripts/build-rust-android.sh).
        minSdk = 26
        targetSdk = flutter.targetSdkVersion
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    // The Rust core is built for arm64 and x86_64 only; a plugin's 32-bit library must not make a 32-bit phone think
    // it can install an app that cannot load the core.
    packaging {
        jniLibs {
            excludes += setOf("lib/armeabi-v7a/**", "lib/x86/**")
        }
    }

    // The release key lives outside the repository: key.properties (storeFile, storePassword, keyAlias, keyPassword)
    // and the keystore are read from $REGIA_SIGNING_DIR (scripts/make-keystore.sh creates them). Without them the
    // build falls back to the debug key, which is fine for your own phone but not for testers: an update signed
    // with another key cannot be installed over the previous version.
    val signingDir = System.getenv("REGIA_SIGNING_DIR")
    val signingProps = Properties().apply {
        val f = file("$signingDir/key.properties")
        if (signingDir != null && f.exists()) f.inputStream().use { load(it) }
    }
    val hasReleaseKey = !signingProps.isEmpty
    if (hasReleaseKey) {
        signingConfigs {
            create("release") {
                storeFile = file("$signingDir/${signingProps.getProperty("storeFile")}")
                storePassword = signingProps.getProperty("storePassword")
                keyAlias = signingProps.getProperty("keyAlias")
                keyPassword = signingProps.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.getByName(if (hasReleaseKey) "release" else "debug")
        }
    }
}

flutter {
    source = "../.."
}

dependencies {
    coreLibraryDesugaring("com.android.tools:desugar_jdk_libs:2.1.4")
    implementation("androidx.core:core:1.16.0")
    // Tesseract and Leptonica (Apache-2.0, BSD-2-Clause): fetched and checked by scripts/fetch-ocr.sh.
    implementation(files("libs/tesseract4android-4.9.0.aar"))
}
