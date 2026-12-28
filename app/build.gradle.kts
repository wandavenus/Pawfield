plugins {
    id("com.android.application")
}

android {
    namespace = "dev.wndavenz.pawfield"
    compileSdk = 36
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "dev.wndavenz.pawfield"
        minSdk = 26
        targetSdk = 36
        versionCode = 18
        versionName = "1.15"

        ndk {
            abiFilters += "arm64-v8a"
        }
    }

    buildTypes {
        release {
            // R8 + shrink resources atas perintah pemilik (02.20 WIB):
            // APK sekecil mungkin, keep rules JNI di proguard-rules.pro.
            isMinifyEnabled = true
            isShrinkResources = true
            signingConfig = signingConfigs.getByName("debug")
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
