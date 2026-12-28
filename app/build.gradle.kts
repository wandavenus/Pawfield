plugins {
    id("com.android.application")
}

// Debug keystore tetap (Actions secrets) biar APK bs ditimpa install
// tanpa uninstall. Keystore + password ga pernah masuk repo; lokal
// tanpa env ini jatuh ke debug signing bawaan. Ini debug key buat
// app hobi, bkn release key.
val pawfieldKeystorePath = providers.environmentVariable("PAWFIELD_KEYSTORE_PATH").orNull
val pawfieldKeystorePassword =
    providers.environmentVariable("PAWFIELD_KEYSTORE_PASSWORD").orNull
val pawfieldKeyAlias = providers.environmentVariable("PAWFIELD_KEY_ALIAS").orNull
// Env signing setengah-setengah = error jelas di awal, bkn gagal
// signing buram di akhir / diam-diam jatuh ke debug key lain.
if ((pawfieldKeystorePath == null) != (pawfieldKeystorePassword == null) ||
    (pawfieldKeystorePath == null) != (pawfieldKeyAlias == null)
) {
    throw GradleException(
        "Env signing Pawfield ga lengkap: PAWFIELD_KEYSTORE_PATH, " +
            "PAWFIELD_KEYSTORE_PASSWORD, PAWFIELD_KEY_ALIAS hrs " +
            "bertiga atau ga sama sekali."
    )
}

android {
    namespace = "dev.wndavenz.pawfield"
    compileSdk = 36
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "dev.wndavenz.pawfield"
        minSdk = 26
        targetSdk = 36
        versionCode = 21
        versionName = "1.18"

        ndk {
            abiFilters += "arm64-v8a"
        }
    }

    signingConfigs {
        if (pawfieldKeystorePath != null) {
            create("pawfieldDebug") {
                storeFile = file(pawfieldKeystorePath)
                storePassword = pawfieldKeystorePassword
                keyAlias = pawfieldKeyAlias
                keyPassword = storePassword
            }
        }
    }

    buildTypes {
        release {
            // R8 + shrink resources atas perintah pemilik (02.20 WIB):
            // APK sekecil mungkin, keep rules JNI di proguard-rules.pro.
            isMinifyEnabled = true
            isShrinkResources = true
            signingConfig = signingConfigs.getByName(
                if (pawfieldKeystorePath != null) "pawfieldDebug" else "debug"
            )
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
        debug {
            // Varian debug tanpa minify buat banding ukuran sblm/sesudah.
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        jniLibs {
            // .so sudah strip; jangan strip ulang / kompres aneh-aneh.
            keepDebugSymbols += "**/libpawfield.so"
        }
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

dependencies {
    testImplementation("junit:junit:4.13.2")
}

// .so native ga masuk git (jniLibs di-gitignore): build release
// tanpa .so hrs gagal keras, bkn APK lolos tp crash pas dibuka.
val verifyNativeLib = tasks.register("verifyNativeLib") {
    val so = layout.projectDirectory.file(
        "src/main/jniLibs/arm64-v8a/libpawfield.so"
    )
    inputs.file(so).optional()
    doLast {
        val f = so.asFile
        if (!f.isFile || f.length() == 0L) {
            throw GradleException(
                "libpawfield.so ga ada/kosong di jniLibs/arm64-v8a. " +
                    "Jalanin native/build-native.sh dl."
            )
        }
    }
}
tasks.configureEach {
    if (name == "assembleRelease") dependsOn(verifyNativeLib)
}
